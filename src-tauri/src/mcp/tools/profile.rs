//! The tools on the user of the profile: their data and its changes.

use rmcp::{
    ErrorData as McpError, handler::server::wrapper::Parameters, model::CallToolResult, schemars,
    tool, tool_router,
};
use serde::Deserialize;
use serde_json::json as value;
use tauri_rs_ts_ipc::TsEvent;

use crate::{
    dao::user::{Gender, User, UserKey, parse_birth_date, parse_height},
    logic::user,
    mcp::{
        confirm::{Change, NONE, detail},
        output::{ProfileOut, Units},
        server::{CoachServer, declined, failed, invalid, json},
    },
    utils::{events::UserChanged, translations::translate},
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
}

#[tool_router(router = profile_router, vis = "pub(crate)")]
impl CoachServer {
    #[tool(
        annotations(read_only_hint = true),
        description = "The user of the profile (gender, birth date, height) and the weight unit of every load."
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
        })
    }

    #[tool(
        description = "Changes the data of the user that `get_profile` gives: gender, birth date \
                       and height; what is left out stays as it is. The user confirms it in the app first."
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
