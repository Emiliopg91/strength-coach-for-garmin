//! The tools on the daily health metrics from Garmin Connect.

use std::collections::BTreeMap;

use rmcp::{
    ErrorData as McpError, handler::server::wrapper::Parameters, model::CallToolResult, schemars,
    tool, tool_router,
};
use serde::Deserialize;
use serde_json::json as value;

use crate::{
    dao::body::{health::Health, nutrition::Nutrition},
    logic::body,
    mcp::{
        confirm::{Change, NONE, bold, detail},
        output::{HealthOut, date, parse_date},
        server::{CoachServer, declined, failed, internal, invalid, json},
        tools::{RangeParams, range},
    },
    utils::{time::today_local_midnight, translations::translate_and_replace},
};

#[derive(Deserialize, schemars::JsonSchema)]
pub(super) struct MacrosParams {
    /// The day, as YYYY-MM-DD. Defaults to today
    date: Option<String>,
    /// Protein eaten, in grams
    protein: Option<u16>,
    /// Carbohydrates eaten, in grams
    carbs: Option<u16>,
    /// Fat eaten, in grams
    fat: Option<u16>,
}

#[tool_router(router = health_router, vis = "pub(crate)")]
impl CoachServer {
    #[tool(
        annotations(read_only_hint = true),
        description = "Daily health metrics from Garmin Connect in a range of days, oldest first, \
                       to judge the recovery and fatigue of the user. The HRV and the sleep are \
                       those of the night ending that morning, with the minutes of each stage and awake, and \
                       the times of falling asleep and waking up: hrvMs is its average, to compare \
                       with the balanced baseline of the user (hrvBaselineLowMs to \
                       hrvBaselineHighMs) rather than with fixed values. Stress levels go from 0 \
                       to 100; bodyBatteryLatest is the last level of the Body Battery of the day. A pending day \
                       wasn't over when downloaded, so its totals (steps, stress, Body Battery, \
                       intensity minutes, calories) are partial. stepsGoal is the goal of steps of \
                       that day. caloriesConsumedKcal is what the \
                       user ate: the calories of the macronutrients if they entered the three, or \
                       else those logged in Connect. caloriesTotalKcal are all burned that day, \
                       caloriesActiveKcal included: don't add them up. proteinG, carbsG and fatG are the \
                       macronutrients entered by the user in the app, or else logged in Connect, at 4, 4 and 9 kcal per gram. \
                       A day may only have the macronutrients entered. Missing values are left out. Defaults \
                       to the last 30 days."
    )]
    async fn get_health(
        &self,
        Parameters(params): Parameters<RangeParams>,
    ) -> Result<CallToolResult, McpError> {
        let (from, to) = range(&params.from, &params.to, 30)?;
        let (health, nutrition) = self
            .pool
            .run_in_connection(async move |conn| {
                Ok((
                    Health::get_by_range(conn, Some((from, to))).await?,
                    Nutrition::get_by_range(conn, Some((from, to))).await?,
                ))
            })
            .await
            .map_err(internal)?;
        // Downloaded apart, so a day may have just one of them
        let mut days: BTreeMap<u32, (Option<&Health>, Option<&Nutrition>)> = BTreeMap::new();
        for day in &health {
            days.entry(day.date).or_default().0 = Some(day);
        }
        for day in &nutrition {
            days.entry(day.date).or_default().1 = Some(day);
        }
        json(
            &days
                .into_iter()
                .map(|(day, (health, nutrition))| HealthOut::new(day, health, nutrition))
                .collect::<Vec<_>>(),
        )
    }

    #[tool(
        description = "Records the macronutrients eaten on a day, in grams, as the user tells them: \
                       never estimate them. If they tell the foods instead and have Connect+, use `log_food`. Those left out keep the value the day already had, if \
                       any. They prevail over those logged in Connect, and with the three given the calories \
                       consumed are worked out from them. The user confirms it in the app first."
    )]
    async fn save_macros(
        &self,
        Parameters(params): Parameters<MacrosParams>,
    ) -> Result<CallToolResult, McpError> {
        let day = match &params.date {
            Some(day) => parse_date(day).map_err(invalid)?,
            None => today_local_midnight().unwrap_or_default(),
        };
        if Some(day) > today_local_midnight() {
            return Err(invalid(format!("{} is yet to come", date(day))));
        }
        let stored = self
            .pool
            .run_in_connection(async move |conn| {
                Ok(Nutrition::get_by_range(conn, Some((day, day))).await?)
            })
            .await
            .map_err(internal)?
            .pop()
            .unwrap_or_default();
        let [protein, carbs, fat] = stored.macros();

        let units = self.units();
        let grams = |value: u16| format!("{value} g");
        let changes: Vec<Change> = [
            ("protein", protein, params.protein),
            ("carbs", carbs, params.carbs),
            ("fat", fat, params.fat),
        ]
        .into_iter()
        .filter(|(_, before, after)| after.is_some() && before != after)
        .filter_map(|(key, before, after)| {
            Some(Change::new(
                units.text(key),
                before.map_or(NONE.to_string(), grams),
                grams(after?),
            ))
        })
        .collect();
        if changes.is_empty() {
            return Err(invalid(format!(
                "Those macronutrients are recorded on {} already",
                date(day)
            )));
        }
        let header = translate_and_replace("confirm_macros", &[&bold(&date(day))], units.lang);
        let Some(app) = self.confirm(detail(&units, header, &changes)).await else {
            return Ok(declined());
        };

        body::save_macros(
            &self.pool,
            &self.settings,
            day,
            params.protein.or(protein),
            params.carbs.or(carbs),
            params.fat.or(fat),
        )
        .await
        .map_err(failed)?;
        self.changed(&app).await;
        json(&value!({ "saved": true, "date": date(day) }))
    }
}
