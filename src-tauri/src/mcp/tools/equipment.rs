//! The tools on the gym equipment and how each exercise is loaded with it.

use rmcp::{
    ErrorData as McpError, handler::server::wrapper::Parameters, model::CallToolResult, schemars,
    tool, tool_router,
};
use serde::Deserialize;
use serde_json::json as value;
use tauri::Manager;

use crate::{
    ConnectHandle, MtpLock,
    dao::{
        equipment::EquipmentKind,
        exercises::{Exercise, equipment::ExerciseEquipment},
    },
    dto::equipment::{EquipmentItem, EquipmentUpdate, ExerciseLoading},
    logic::equipment,
    mcp::{
        confirm::{Change, NONE, bold, detail},
        output::Units,
        server::{CoachServer, declined, failed, internal, invalid, json},
        tools::parse_exercise_id,
    },
    utils::translations::translate_and_replace,
};

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct EquipmentParams {
    /// The `id` of the equipment to change, as `get_equipment` gives it; leave it out to add one
    id: Option<u16>,
    /// Barbell, Dumbbell, AdjustableDumbbell, Plate, Ballast or Band. It can't change on an edit
    kind: String,
    /// Name of barbells, dumbbells and ballast, e.g. "Olympic bar"; plates and bands have none
    name: Option<String>,
    /// In the weight unit of the profile: of each one, of each ingot for ballast, the resistance
    /// for bands. Not for adjustable dumbbells
    weight: Option<f32>,
    /// Weights that can be selected on adjustable dumbbells, in the weight unit of the profile
    weights: Option<Vec<f32>>,
    /// Units, not pairs: ingots for ballast
    count: u8,
}

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct EquipmentIdParams {
    /// The `id` of the equipment, as `get_equipment` gives it
    id: u16,
}

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct ExerciseLoadingParams {
    /// The id of the exercise, as "category:id", e.g. "4:21"
    exercise_id: String,
    /// True to leave it without equipment; the other fields are then ignored
    clear: Option<bool>,
    /// `id` of the barbell or dumbbell, as `get_equipment` gives it
    bar_id: Option<u16>,
    /// `id` of the ballast: worn full along with a bar; on its own, with the ingots that add up
    /// to the weight
    ballast_id: Option<u16>,
    /// Dumbbells held at once, 1 or 2, sharing the weight, only with a dumbbell as the bar. Left
    /// out, one if the exercise is unilateral, else two
    dumbbells: Option<u8>,
    /// With the bands that add up to its weight, alone
    bands: Option<bool>,
    /// With the plates that add up to its weight, held without a bar; ballast may go along
    plates: Option<bool>,
}

#[tool_router(router = equipment_router, vis = "pub(crate)")]
impl CoachServer {
    #[tool(
        annotations(read_only_hint = true),
        description = "The gym equipment of the user, heaviest first: bars, dumbbells, adjustable \
                       dumbbells with their selectable weights, plates, ballast and bands, with \
                       their ids and how many exercises use each. Loads must be possible with it."
    )]
    async fn get_equipment(&self) -> Result<CallToolResult, McpError> {
        let equipment = equipment::get_equipment(&self.pool, &self.settings)
            .await
            .map_err(|e| McpError::internal_error(e, None))?;
        let units = self.units();
        json(
            &equipment
                .iter()
                .map(|e| units.equipment(e))
                .collect::<Vec<_>>(),
        )
    }

    #[tool(
        description = "Adds a piece of gym equipment, or changes the name, weight and count of \
                       one. The workouts with plate notes are updated and sent to the watch. The \
                       user confirms it in the app first."
    )]
    async fn save_equipment(
        &self,
        Parameters(params): Parameters<EquipmentParams>,
    ) -> Result<CallToolResult, McpError> {
        let units = self.units();
        let kind = parse_equipment_kind(&params.kind)?;
        let hundredths = |value: f32| -> Result<u16, McpError> {
            let value = (units.kg(value) * 100.0).round();
            if !(0.0..=f32::from(u16::MAX)).contains(&value) {
                return Err(invalid(format!("Weight out of range: {value}")));
            }
            Ok(value as u16)
        };
        let weights = params
            .weights
            .clone()
            .unwrap_or_default()
            .into_iter()
            .map(hundredths)
            .collect::<Result<Vec<_>, _>>()?;
        let update = EquipmentUpdate {
            id: params.id,
            kind,
            name: params.name.clone().unwrap_or_default(),
            weight: params.weight.map(hundredths).transpose()?.unwrap_or(0),
            weights,
            count: params.count,
        };
        equipment::validate(&update).map_err(|e| invalid(e.into()))?;

        let stored = match params.id {
            Some(id) => {
                let stored = equipment::get_equipment(&self.pool, &self.settings)
                    .await
                    .map_err(failed)?
                    .into_iter()
                    .find(|e| e.id == id)
                    .ok_or_else(|| invalid(format!("No equipment with id {id}")))?;
                if stored.kind != kind {
                    return Err(invalid(format!(
                        "The equipment {id} is a {}: its kind can't change",
                        stored.kind.as_str()
                    )));
                }
                Some(stored)
            }
            None => None,
        };

        let unit = units.weight_unit();
        let kg = |w: u16| format!("{} {unit}", units.weight(f32::from(w) / 100.0));
        let item_weights = |weights: &[u16]| {
            weights
                .iter()
                .map(|&w| units.weight(f32::from(w) / 100.0).to_string())
                .collect::<Vec<_>>()
                .join(", ")
                + " "
                + unit
        };
        let name = update.name.trim().to_string();
        let mut values = Vec::new();
        let mut push = |label: &str, before: Option<String>, after: String| match before {
            Some(before) if before == after => {}
            Some(before) => values.push(Change::new(units.text(label), before, after)),
            None => values.push(Change::added(units.text(label), after)),
        };
        if kind.has_name() {
            push(
                "name",
                stored.as_ref().map(|e| e.name.clone()),
                name.clone(),
            );
        }
        let (weight_label, count_label) = equipment_labels(kind);
        if kind == EquipmentKind::AdjustableDumbbell {
            let mut sorted = update.weights.clone();
            sorted.sort_unstable();
            sorted.dedup();
            push(
                weight_label,
                stored.as_ref().map(|e| item_weights(&e.weights)),
                item_weights(&sorted),
            );
        } else {
            push(
                weight_label,
                stored.as_ref().map(|e| kg(e.weight)),
                kg(update.weight),
            );
        }
        push(
            count_label,
            stored.as_ref().map(|e| e.count.to_string()),
            update.count.to_string(),
        );
        if stored.is_some() && values.is_empty() {
            return Err(invalid("Nothing changes".into()));
        }
        let label = equipment_label(&units, kind, &name, update.weight);
        let header = match &stored {
            Some(stored) => translate_and_replace(
                "confirm_equipment_edit",
                &[&bold(&equipment_label(
                    &units,
                    kind,
                    &stored.name,
                    stored.weight,
                ))],
                units.lang,
            ),
            None => translate_and_replace("confirm_equipment_add", &[&bold(&label)], units.lang),
        };
        let detail = detail(&units, header, &values);
        let Some(app) = self.confirm(detail).await else {
            return Ok(declined());
        };

        equipment::save_equipment(
            &self.pool,
            &self.settings,
            &app.state::<ConnectHandle>(),
            &app.state::<MtpLock>(),
            update,
        )
        .await
        .map_err(failed)?;
        self.changed(&app).await;
        json(&value!({ "saved": true }))
    }

    #[tool(
        description = "Deletes a piece of gym equipment. The exercises loaded with it are left \
                       without equipment, and the workouts with plate notes are updated and sent \
                       to the watch. The user confirms it in the app first."
    )]
    async fn delete_equipment(
        &self,
        Parameters(params): Parameters<EquipmentIdParams>,
    ) -> Result<CallToolResult, McpError> {
        let id = params.id;
        let stored = equipment::get_equipment(&self.pool, &self.settings)
            .await
            .map_err(failed)?
            .into_iter()
            .find(|e| e.id == id)
            .ok_or_else(|| invalid(format!("No equipment with id {id}")))?;

        let units = self.units();
        let label = equipment_label(&units, stored.kind, &stored.name, stored.weight);
        let detail = translate_and_replace(
            "confirm_equipment_delete",
            &[&bold(&label), &stored.exercises.to_string()],
            units.lang,
        );
        let Some(app) = self.confirm_deletion(detail).await else {
            return Ok(declined());
        };

        equipment::delete_equipment(
            &self.pool,
            &self.settings,
            &app.state::<ConnectHandle>(),
            &app.state::<MtpLock>(),
            id,
        )
        .await
        .map_err(failed)?;
        self.changed(&app).await;
        json(&value!({ "deleted": true }))
    }

    #[tool(
        description = "Sets how an exercise is loaded with the gym equipment (`get_equipment`): a \
                       bar, ballast, plates without a bar or bands, or none. Its workouts get the \
                       plate notes for it and are sent to the watch. The user confirms it in the \
                       app first."
    )]
    async fn set_exercise_loading(
        &self,
        Parameters(params): Parameters<ExerciseLoadingParams>,
    ) -> Result<CallToolResult, McpError> {
        let (category, id) = parse_exercise_id(&params.exercise_id)?;
        let loading = (!params.clear.unwrap_or(false)).then(|| ExerciseLoading {
            bar: params.bar_id,
            ballast: params.ballast_id,
            dumbbells: params.dumbbells,
            bands: params.bands.unwrap_or(false),
            plates: params.plates.unwrap_or(false),
        });
        let (exists, stored) = self
            .pool
            .run_in_connection(async move |conn| {
                Ok((
                    Exercise::get(conn, category, id).await?.is_some(),
                    ExerciseEquipment::get(conn, category, id).await?,
                ))
            })
            .await
            .map_err(internal)?;
        if !exists {
            return Err(invalid(format!(
                "No exercise with id {}",
                params.exercise_id
            )));
        }
        let items = equipment::get_equipment(&self.pool, &self.settings)
            .await
            .map_err(failed)?;
        let kind = |id: Option<u16>| {
            id.and_then(|id| items.iter().find(|e| e.id == id))
                .map(|e| e.kind)
        };
        if let Some(loading) = &loading {
            equipment::check_loading(loading, kind(loading.bar), kind(loading.ballast))
                .map_err(|e| invalid(e.into()))?;
        }

        let units = self.units();
        let before = loading_text(&units, stored.map(ExerciseLoading::from).as_ref(), &items);
        let after = loading_text(&units, loading.as_ref(), &items);
        if before == after {
            return Err(invalid("Nothing changes".into()));
        }
        let header = translate_and_replace(
            "confirm_exercise_loading",
            &[&bold(&units.exercise(category, id))],
            units.lang,
        );
        let detail = detail(
            &units,
            header,
            &[Change::new(units.text("equipment"), before, after)],
        );
        let Some(app) = self.confirm(detail).await else {
            return Ok(declined());
        };

        equipment::set_exercise_loading(
            &self.pool,
            &self.settings,
            &app.state::<ConnectHandle>(),
            &app.state::<MtpLock>(),
            category,
            id,
            loading,
        )
        .await
        .map_err(failed)?;
        self.changed(&app).await;
        json(&value!({ "updated": true }))
    }
}

/// The kind of equipment named `kind`.
pub(crate) fn parse_equipment_kind(kind: &str) -> Result<EquipmentKind, McpError> {
    [
        EquipmentKind::Barbell,
        EquipmentKind::Dumbbell,
        EquipmentKind::AdjustableDumbbell,
        EquipmentKind::Plate,
        EquipmentKind::Ballast,
        EquipmentKind::Band,
    ]
    .into_iter()
    .find(|k| k.as_str().eq_ignore_ascii_case(kind.trim()))
    .ok_or_else(|| invalid(format!("Unknown kind of equipment '{kind}'")))
}

/// Translation keys of the weight and the count of `kind`, as the equipment view labels them.
fn equipment_labels(kind: EquipmentKind) -> (&'static str, &'static str) {
    match kind {
        EquipmentKind::AdjustableDumbbell => ("equipment_selectable_weights", "equipment_units"),
        EquipmentKind::Band => ("equipment_resistance", "equipment_units"),
        EquipmentKind::Ballast => ("equipment_ingot_weight", "equipment_ingots"),
        _ => ("weight", "equipment_units"),
    }
}

/// The equipment as the user knows it: its kind and name, or its weight for plates and bands,
/// given in hundredths of a kg.
pub(crate) fn equipment_label(
    units: &Units,
    kind: EquipmentKind,
    name: &str,
    weight: u16,
) -> String {
    let kind_name = units.text(&format!("equipment_kind_{}", kind.as_str()));
    if kind.has_name() {
        format!("{kind_name} {}", name.trim())
    } else {
        format!(
            "{kind_name} {} {}",
            units.weight(f32::from(weight) / 100.0),
            units.weight_unit()
        )
    }
}

/// How an exercise is loaded as the user knows it, e.g. "Barbell Olympic + Ballast Vest", with
/// the names of `items`; [`NONE`] without equipment.
pub(crate) fn loading_text(
    units: &Units,
    loading: Option<&ExerciseLoading>,
    items: &[EquipmentItem],
) -> String {
    let Some(loading) = loading else {
        return NONE.to_string();
    };
    let name = |id: u16| {
        items
            .iter()
            .find(|e| e.id == id)
            .map(|e| equipment_label(units, e.kind, &e.name, e.weight))
            .unwrap_or_else(|| id.to_string())
    };
    let mut parts = Vec::new();
    if loading.bands {
        parts.push(units.text("exercise_bands"));
    }
    if loading.plates {
        parts.push(units.text("exercise_plates"));
    }
    if let Some(bar) = loading.bar {
        let mut bar = name(bar);
        if let Some(dumbbells) = loading.dumbbells {
            bar.push_str(&format!(" x{dumbbells}"));
        }
        parts.push(bar);
    }
    if let Some(ballast) = loading.ballast {
        parts.push(name(ballast));
    }
    parts.join(" + ")
}
