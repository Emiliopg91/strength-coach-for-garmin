//! The tools on the user of the profile: their data and its changes.

use rmcp::{
    ErrorData as McpError, handler::server::wrapper::Parameters, model::CallToolResult, schemars,
    tool, tool_router,
};
use serde::Deserialize;
use serde_json::json as value;
use tauri_rs_ts_ipc::TsEvent;

use crate::{
    dao::user::{DailyActivity, Gender, User, UserKey, WeightGoal, parse_birth_date, parse_height},
    logic::user,
    mcp::{
        confirm::{Change, NONE, detail},
        output::{ProfileOut, Units},
        server::{CoachServer, declined, failed, invalid, json},
    },
    utils::{
        events::UserChanged,
        translations::{translate, translate_and_replace},
    },
};

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct UserParams {
    /// Male or Female
    gender: Option<String>,
    /// As YYYY-MM-DD; empty clears it
    birth_date: Option<String>,
    /// In centimeters, 50-250; 0 clears it
    height_cm: Option<u16>,
    /// Sedentary (sitting most of the day), Light (on foot at times), Active (on foot most of the
    /// day) or Physical (physical job)
    daily_activity: Option<String>,
    /// Change of body weight a week aimed at: LoseHalf, LoseQuarter, LoseEighth, Maintain,
    /// GainEighth, GainQuarter or GainHalf. A half is 0.5 kg, or 1 lb with the weight in pounds
    weight_goal: Option<String>,
}

#[tool_router(router = profile_router, vis = "pub(crate)")]
impl CoachServer {
    #[tool(
        annotations(read_only_hint = true),
        description = "The user of the profile (gender, birth date, height, daily activity, weight \
                       goal) and the weight unit of every load."
    )]
    async fn get_profile(&self) -> Result<CallToolResult, McpError> {
        let user = User::get(&self.pool).await;
        let units = self.units();
        json(&ProfileOut {
            weight_unit: units.weight_unit(),
            language: format!("{:?}", units.lang),
            gender: user.gender.map(|g| g.to_string()),
            birth_date: user.birth_date,
            height_cm: user.height,
            daily_activity: user.daily_activity.to_string(),
            weight_goal: user.weight_goal.to_string(),
        })
    }

    #[tool(
        description = "Changes the data of the user that `get_profile` gives: gender, birth date, \
                       height, daily activity and weight goal, which set the target calories; \
                       what is left out stays as it is. The user confirms it in the app first."
    )]
    async fn update_user(
        &self,
        Parameters(params): Parameters<UserParams>,
    ) -> Result<CallToolResult, McpError> {
        let current = User::get(&self.pool).await;
        let units = self.units();
        let mut values: Vec<(UserKey, String)> = Vec::new();
        let mut changes = Vec::new();

        if let Some(value) = &params.gender {
            let gender = value.trim().parse::<Gender>().map_err(invalid)?;
            if current.gender != Some(gender) {
                changes.push(Change::new(
                    units.text("gender"),
                    current
                        .gender
                        .map_or(NONE.to_string(), |g| gender_text(&units, g)),
                    gender_text(&units, gender),
                ));
                values.push((UserKey::Gender, gender.to_string()));
            }
        }
        if let Some(value) = &params.birth_date {
            let birth_date = parse_birth_date(value.trim()).map_err(invalid)?;
            if current.birth_date != birth_date {
                changes.push(Change::new(
                    units.text("birth_date"),
                    current.birth_date.clone().unwrap_or(NONE.to_string()),
                    birth_date.clone().unwrap_or(NONE.to_string()),
                ));
                values.push((UserKey::BirthDate, birth_date.unwrap_or_default()));
            }
        }
        if let Some(cm) = params.height_cm {
            let height = match cm {
                0 => None,
                cm => parse_height(&cm.to_string()).map_err(invalid)?,
            };
            if current.height != height {
                let text = |h: Option<u16>| h.map_or(NONE.to_string(), |h| format!("{h} cm"));
                changes.push(Change::new(
                    units.text("height"),
                    text(current.height),
                    text(height),
                ));
                values.push((
                    UserKey::Height,
                    height.map(|h| h.to_string()).unwrap_or_default(),
                ));
            }
        }
        if let Some(value) = &params.daily_activity {
            let activity = value.trim().parse::<DailyActivity>().map_err(invalid)?;
            if current.daily_activity != activity {
                let text = |a: DailyActivity| {
                    units.text(&format!("daily_activity_{}", a.to_string().to_lowercase()))
                };
                changes.push(Change::new(
                    units.text("daily_activity"),
                    text(current.daily_activity),
                    text(activity),
                ));
                values.push((UserKey::DailyActivity, activity.to_string()));
            }
        }
        if let Some(value) = &params.weight_goal {
            let goal = value.trim().parse::<WeightGoal>().map_err(invalid)?;
            if current.weight_goal != goal {
                changes.push(Change::new(
                    units.text("weight_goal"),
                    goal_text(&units, current.weight_goal),
                    goal_text(&units, goal),
                ));
                values.push((UserKey::WeightGoal, goal.to_string()));
            }
        }
        if values.is_empty() {
            return Err(invalid("Nothing to change".into()));
        }

        let header = translate("confirm_user", units.lang);
        let detail = detail(&units, header, &changes);
        let Some(app) = self.confirm(detail).await else {
            return Ok(declined());
        };

        let values: Vec<(UserKey, &str)> = values.iter().map(|(k, v)| (*k, v.as_str())).collect();
        user::update_user_values(&self.pool, &self.settings, &values)
            .await
            .map_err(failed)?;
        let _ = UserChanged.emit(&app);
        self.changed(&app).await;
        json(&value!({ "updated": true, "changed": values.len() }))
    }
}

/// A gender as the app shows it.
fn gender_text(units: &Units, gender: Gender) -> String {
    units.text(&format!("gender_{}", gender.to_string().to_lowercase()))
}

/// A weight goal as the app shows it: what changes a week, in the weight unit of the profile.
fn goal_text(units: &Units, goal: WeightGoal) -> String {
    // A half is 0.5 kg or 1 lb
    let halves: f32 = match goal {
        WeightGoal::LoseHalf => -1.0,
        WeightGoal::LoseQuarter => -0.5,
        WeightGoal::LoseEighth => -0.25,
        WeightGoal::Maintain => return units.text("weight_goal_maintain"),
        WeightGoal::GainEighth => 0.25,
        WeightGoal::GainQuarter => 0.5,
        WeightGoal::GainHalf => 1.0,
    };
    let amount = if units.pounds() { halves } else { halves / 2.0 };
    translate_and_replace(
        if amount < 0.0 {
            "weight_goal_lose"
        } else {
            "weight_goal_gain"
        },
        &[&format!("{} {}", amount.abs(), units.weight_unit())],
        units.lang,
    )
}
