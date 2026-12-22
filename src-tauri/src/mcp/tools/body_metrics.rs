//! The tools on the body weight and composition.

use rmcp::{
    ErrorData as McpError, handler::server::wrapper::Parameters, model::CallToolResult, schemars,
    tool, tool_router,
};
use serde::Deserialize;
use serde_json::json as value;

use crate::{
    dao::body_metric::BodyMetric,
    dto::body_metrics::BodyMetricListItem,
    logic::body_metrics,
    mcp::{
        confirm::{Change, bold, detail},
        output::{BodyMetricOut, date, parse_date},
        server::{CoachServer, declined, failed, internal, invalid, json},
        tools::{RangeParams, range},
    },
    utils::{
        time::today_local_midnight,
        translations::translate_and_replace,
        weight::{from_kg, to_kg},
    },
};

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct BodyMetricParams {
    /// The day, as YYYY-MM-DD. Defaults to today
    date: Option<String>,
    /// Body weight, in the weight unit of the profile
    weight: f32,
    /// Body fat, in percent
    fat_pct: Option<f32>,
    /// Muscle mass, in the weight unit of the profile
    muscle_mass: Option<f32>,
    /// Body water, in percent
    water_pct: Option<f32>,
}

#[tool_router(router = body_metrics_router, vis = "pub(crate)")]
impl CoachServer {
    #[tool(
        annotations(read_only_hint = true),
        description = "Body weight and composition measures in a range of days, oldest first. Fat \
                       and water are percentages."
    )]
    async fn get_body_metrics(
        &self,
        Parameters(params): Parameters<RangeParams>,
    ) -> Result<CallToolResult, McpError> {
        let (from, to) = range(&params.from, &params.to, 90)?;
        let metrics = self
            .pool
            .run_in_connection(async move |conn| Ok(BodyMetric::get_by_range(conn, None).await?))
            .await
            .map_err(internal)?;
        let units = self.units();
        let positive = |v: f32| (v > 0.0).then_some(v);
        let mut out: Vec<BodyMetricOut> = metrics
            .iter()
            .filter(|m| m.date >= from && m.date <= to)
            .map(|m| BodyMetricOut {
                date: date(m.date),
                weight: units.weight(to_kg(m.weight)),
                fat_pct: positive(m.fat_ratio),
                muscle_mass: positive(to_kg(m.muscle_mass)).map(|w| units.weight(w)),
                water_pct: positive(m.water_ratio),
            })
            .collect();
        out.sort_by(|a, b| a.date.cmp(&b.date));
        json(&out)
    }

    #[tool(
        description = "Records the body weight of a day, with the body composition if known. A \
                       day holds one record: one already there is not replaced. The user confirms \
                       it in the app first."
    )]
    async fn add_body_metric(
        &self,
        Parameters(params): Parameters<BodyMetricParams>,
    ) -> Result<CallToolResult, McpError> {
        let day = match &params.date {
            Some(day) => parse_date(day).map_err(invalid)?,
            None => today_local_midnight().unwrap_or_default(),
        };
        if day > today_local_midnight().unwrap_or(u32::MAX) {
            return Err(invalid("The day is in the future".into()));
        }
        let percent = |name: &str, value: Option<f32>| match value {
            Some(v) if !(0.0..100.0).contains(&v) => {
                Err(invalid(format!("{name} {v} out of 0-100")))
            }
            v => Ok(v.unwrap_or(0.0)),
        };
        let fat = percent("Body fat", params.fat_pct)?;
        let water = percent("Body water", params.water_pct)?;
        if params.weight <= 0.0 || params.muscle_mass.is_some_and(|m| m <= 0.0) {
            return Err(invalid("Weights must be positive".into()));
        }
        let exists = self
            .pool
            .run_in_connection(async |conn| Ok(BodyMetric::get_dates(conn).await?))
            .await
            .map_err(internal)?
            .contains(&day);
        if exists {
            return Err(invalid(format!(
                "There is a record on {} already",
                date(day)
            )));
        }

        let units = self.units();
        let unit = units.weight_unit();
        let mut values = vec![Change::added(
            units.text("weight"),
            format!("{} {unit}", params.weight),
        )];
        if let Some(fat) = params.fat_pct {
            values.push(Change::added(units.text("fat_ratio"), format!("{fat} %")));
        }
        if let Some(muscle) = params.muscle_mass {
            values.push(Change::added(
                units.text("muscle_mass"),
                format!("{muscle} {unit}"),
            ));
        }
        if let Some(water) = params.water_pct {
            values.push(Change::added(
                units.text("water_ratio"),
                format!("{water} %"),
            ));
        }
        let header = translate_and_replace("confirm_body_metric", &[&bold(&date(day))], units.lang);
        let detail = detail(&units, header, &values);
        let Some(app) = self.confirm(detail).await else {
            return Ok(declined());
        };

        // Rounded as stored, in tenths of a kg
        let kg = |value: f32| to_kg(from_kg(units.kg(value)));
        body_metrics::add_body_measures(
            &self.pool,
            &self.settings,
            BodyMetricListItem {
                date: day,
                weight: kg(params.weight),
                fat_ratio: fat,
                muscle_mass: params.muscle_mass.map(kg).unwrap_or(0.0),
                water_ratio: water,
            },
        )
        .await
        .map_err(failed)?;
        self.changed(&app).await;
        json(&value!({ "added": true, "date": date(day) }))
    }
}
