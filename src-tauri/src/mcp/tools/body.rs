//! The tools on the body weight, composition and measurements.

use rmcp::{
    ErrorData as McpError, handler::server::wrapper::Parameters, model::CallToolResult, schemars,
    tool, tool_router,
};
use serde::Deserialize;
use serde_json::json as value;

use crate::{
    dao::{body_composition::BodyComposition, body_measurement::BodyMeasurement},
    dto::body::{BodyCompositionItem, BodyMeasurementsItem},
    logic::body,
    mcp::{
        confirm::{Change, NONE, bold, detail},
        output::{BodyCompositionOut, BodyMeasurementsOut, date, parse_date},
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
pub(super) struct BodyCompositionParams {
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

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct BodyMeasurementsParams {
    /// The day, as YYYY-MM-DD. Defaults to today
    date: Option<String>,
    /// Girth of the neck, in cm
    neck: Option<f32>,
    /// Girth of the chest, in cm
    chest: Option<f32>,
    /// Girth of the waist, in cm
    waist: Option<f32>,
    /// Girth of the hips, in cm
    hips: Option<f32>,
    /// Girth of the arm, in cm
    arm: Option<f32>,
    /// Girth of the thigh, in cm
    thigh: Option<f32>,
}

#[derive(Deserialize, schemars::JsonSchema)]
pub(super) struct BodyEntryParams {
    /// The day of the entry, as YYYY-MM-DD
    date: String,
}

#[tool_router(router = body_router, vis = "pub(crate)")]
impl CoachServer {
    #[tool(
        annotations(read_only_hint = true),
        description = "Body weight and composition measures in a range of days, oldest first. Fat \
                       and water are percentages."
    )]
    async fn get_body_composition(
        &self,
        Parameters(params): Parameters<RangeParams>,
    ) -> Result<CallToolResult, McpError> {
        let (from, to) = range(&params.from, &params.to, 90)?;
        let metrics = self
            .pool
            .run_in_connection(async move |conn| {
                Ok(BodyComposition::get_by_range(conn, None).await?)
            })
            .await
            .map_err(internal)?;
        let units = self.units();
        let positive = |v: f32| (v > 0.0).then_some(v);
        let mut out: Vec<BodyCompositionOut> = metrics
            .iter()
            .filter(|m| m.date >= from && m.date <= to)
            .map(|m| BodyCompositionOut {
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
    async fn add_body_composition(
        &self,
        Parameters(params): Parameters<BodyCompositionParams>,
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
            .run_in_connection(async |conn| Ok(BodyComposition::get_dates(conn).await?))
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
        let header =
            translate_and_replace("confirm_body_composition", &[&bold(&date(day))], units.lang);
        let detail = detail(&units, header, &values);
        let Some(app) = self.confirm(detail).await else {
            return Ok(declined());
        };

        // Rounded as stored, in tenths of a kg
        let kg = |value: f32| to_kg(from_kg(units.kg(value)));
        body::add_body_composition(
            &self.pool,
            &self.settings,
            BodyCompositionItem {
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

    #[tool(
        annotations(destructive_hint = true),
        description = "Deletes the body weight and composition recorded on a day, for good, only \
                       from the app: Garmin Connect keeps its own. The user confirms it in the \
                       app first."
    )]
    async fn delete_body_composition(
        &self,
        Parameters(params): Parameters<BodyEntryParams>,
    ) -> Result<CallToolResult, McpError> {
        let day = parse_date(&params.date).map_err(invalid)?;
        let stored = self
            .pool
            .run_in_connection(async move |conn| {
                Ok(BodyComposition::get_by_range(conn, Some((day, day))).await?)
            })
            .await
            .map_err(internal)?
            .first()
            .map(BodyCompositionItem::from)
            .ok_or_else(|| invalid(format!("No body composition on {}", date(day))))?;

        let units = self.units();
        let weight = |kg: f32| format!("{} {}", units.weight(kg), units.weight_unit());
        let percent = |value: f32| format!("{value} %");
        // Those not measured are stored as 0
        let values: Vec<Change> = [
            ("weight", stored.weight, weight(stored.weight)),
            ("fat_ratio", stored.fat_ratio, percent(stored.fat_ratio)),
            (
                "muscle_mass",
                stored.muscle_mass,
                weight(stored.muscle_mass),
            ),
            (
                "water_ratio",
                stored.water_ratio,
                percent(stored.water_ratio),
            ),
        ]
        .into_iter()
        .filter(|(_, value, _)| *value > 0.0)
        .map(|(key, _, text)| Change::new(units.text(key), text, NONE))
        .collect();
        let header = translate_and_replace(
            "confirm_body_composition_delete",
            &[&bold(&date(day))],
            units.lang,
        );
        let Some(app) = self.confirm_deletion(detail(&units, header, &values)).await else {
            return Ok(declined());
        };

        body::delete_body_composition(&self.pool, &self.settings, day)
            .await
            .map_err(failed)?;
        self.changed(&app).await;
        json(&value!({ "deleted": true, "date": date(day) }))
    }

    #[tool(
        annotations(read_only_hint = true),
        description = "Body measurements (girths of the neck, chest, waist, hips, arm and thigh) taken \
                       with a tape in a range of days, in cm, oldest first. Those not measured on a day are \
                       left out."
    )]
    async fn get_body_measurements(
        &self,
        Parameters(params): Parameters<RangeParams>,
    ) -> Result<CallToolResult, McpError> {
        let range = range(&params.from, &params.to, 365)?;
        let measurements = self
            .pool
            .run_in_connection(async move |conn| {
                Ok(BodyMeasurement::get_by_range(conn, Some(range)).await?)
            })
            .await
            .map_err(internal)?;
        let out: Vec<BodyMeasurementsOut> = measurements
            .iter()
            .rev()
            .map(|m| {
                let m = BodyMeasurementsItem::from(m);
                BodyMeasurementsOut {
                    date: date(m.date),
                    neck_cm: m.neck,
                    chest_cm: m.chest,
                    waist_cm: m.waist,
                    hips_cm: m.hips,
                    arm_cm: m.arm,
                    thigh_cm: m.thigh,
                }
            })
            .collect();
        json(&out)
    }

    #[tool(
        description = "Records body measurements (girths) taken on a day, in cm: neck, chest, waist, \
                       hips, arm or thigh. Those left out keep the value the day already had, if any. \
                       The user confirms it in the app first."
    )]
    async fn save_body_measurements(
        &self,
        Parameters(params): Parameters<BodyMeasurementsParams>,
    ) -> Result<CallToolResult, McpError> {
        let today = today_local_midnight();
        let day = match &params.date {
            Some(day) => parse_date(day).map_err(invalid)?,
            None => today.unwrap_or_default(),
        };
        if day > today.unwrap_or(u32::MAX) {
            return Err(invalid("The day is in the future".into()));
        }
        let given = BodyMeasurementsItem {
            date: day,
            neck: params.neck,
            chest: params.chest,
            waist: params.waist,
            hips: params.hips,
            arm: params.arm,
            thigh: params.thigh,
        };
        // Checked, and rounded as stored
        let given =
            BodyMeasurementsItem::from(&BodyMeasurement::try_from(&given).map_err(invalid)?);
        let current = self
            .pool
            .run_in_connection(async move |conn| {
                Ok(BodyMeasurement::get_by_range(conn, Some((day, day))).await?)
            })
            .await
            .map_err(internal)?
            .first()
            .map(BodyMeasurementsItem::from);
        let before = current.clone().unwrap_or_default();

        let units = self.units();
        let cm = |value: f32| format!("{value} cm");
        let changes: Vec<Change> = [
            ("measurement_neck", before.neck, given.neck),
            ("measurement_chest", before.chest, given.chest),
            ("measurement_waist", before.waist, given.waist),
            ("measurement_hips", before.hips, given.hips),
            ("measurement_arm", before.arm, given.arm),
            ("measurement_thigh", before.thigh, given.thigh),
        ]
        .into_iter()
        .filter(|(_, before, after)| after.is_some() && before != after)
        .filter_map(|(key, before, after)| {
            let (label, after) = (units.text(key), cm(after?));
            Some(match current {
                Some(_) => Change::new(label, before.map_or(NONE.to_string(), cm), after),
                None => Change::added(label, after),
            })
        })
        .collect();
        if changes.is_empty() {
            return Err(invalid(format!(
                "Those measurements are recorded on {} already",
                date(day)
            )));
        }
        let header = translate_and_replace(
            "confirm_body_measurements",
            &[&bold(&date(day))],
            units.lang,
        );
        let Some(app) = self.confirm(detail(&units, header, &changes)).await else {
            return Ok(declined());
        };

        body::save_body_measurements(
            &self.pool,
            &self.settings,
            BodyMeasurementsItem {
                date: day,
                neck: given.neck.or(before.neck),
                chest: given.chest.or(before.chest),
                waist: given.waist.or(before.waist),
                hips: given.hips.or(before.hips),
                arm: given.arm.or(before.arm),
                thigh: given.thigh.or(before.thigh),
            },
        )
        .await
        .map_err(failed)?;
        self.changed(&app).await;
        json(&value!({ "saved": true, "date": date(day) }))
    }

    #[tool(
        annotations(destructive_hint = true),
        description = "Deletes every body measurement (girths) recorded on a day, for good. The \
                       user confirms it in the app first."
    )]
    async fn delete_body_measurements(
        &self,
        Parameters(params): Parameters<BodyEntryParams>,
    ) -> Result<CallToolResult, McpError> {
        let day = parse_date(&params.date).map_err(invalid)?;
        let stored = self
            .pool
            .run_in_connection(async move |conn| {
                Ok(BodyMeasurement::get_by_range(conn, Some((day, day))).await?)
            })
            .await
            .map_err(internal)?
            .first()
            .map(BodyMeasurementsItem::from)
            .ok_or_else(|| invalid(format!("No body measurements on {}", date(day))))?;

        let units = self.units();
        let values: Vec<Change> = [
            ("measurement_neck", stored.neck),
            ("measurement_chest", stored.chest),
            ("measurement_waist", stored.waist),
            ("measurement_hips", stored.hips),
            ("measurement_arm", stored.arm),
            ("measurement_thigh", stored.thigh),
        ]
        .into_iter()
        .filter_map(|(key, value)| {
            Some(Change::new(units.text(key), format!("{} cm", value?), NONE))
        })
        .collect();
        let header = translate_and_replace(
            "confirm_body_measurements_delete",
            &[&bold(&date(day))],
            units.lang,
        );
        let Some(app) = self.confirm_deletion(detail(&units, header, &values)).await else {
            return Ok(declined());
        };

        body::delete_body_measurements(&self.pool, &self.settings, day)
            .await
            .map_err(failed)?;
        self.changed(&app).await;
        json(&value!({ "deleted": true, "date": date(day) }))
    }
}
