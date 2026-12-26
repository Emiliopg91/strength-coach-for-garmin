//! The tools on the exercises: the catalog, their history, and their progression with its
//! suggestions.

use std::collections::HashMap;

use rmcp::{
    ErrorData as McpError, handler::server::wrapper::Parameters, model::CallToolResult, schemars,
    tool, tool_router,
};
use rusqlite_orm::types::value::Value;
use serde::Deserialize;
use serde_json::json as value;
use tauri::Manager;

use crate::{
    ConnectHandle, MtpLock,
    dao::{
        activities::{data::ActivityData, step::ActivityStep},
        exercises::{Exercise, equipment::ExerciseEquipment},
    },
    dto::exercises::ProgressionSuggestion,
    logic::exercises::{
        self,
        helpers::{
            progressions::progression_suggestions,
            queries::{exercise_list, exercises_catalog, fetch_exercise_details},
        },
    },
    mcp::{
        confirm::{Change, NONE, bold, detail, load},
        output::{
            CatalogExerciseOut, ExerciseHistoryOut, ExerciseSessionOut, ExerciseSummaryOut,
            LoadOut, ProgressionOut, RecordOut, date, date_time, sets_heart_rate_by_activity,
        },
        server::{CoachServer, declined, failed, internal, invalid, json},
        tools::parse_exercise_id,
    },
    utils::{
        translations::{Languages, translate, translate_and_replace},
        weight::{from_kg, to_kg},
    },
};

#[derive(Deserialize, schemars::JsonSchema)]
pub(super) struct ExerciseParams {
    /// The id of the exercise, as "category:id", e.g. "4:21"
    id: String,
    /// How many of the latest sessions to return. Defaults to 10
    sessions: Option<usize>,
}

#[derive(Deserialize, schemars::JsonSchema)]
pub(super) struct SearchParams {
    /// Words of the name of the exercise, in the language of the profile or in English, e.g.
    /// "bench press". Every word must match
    query: String,
}

/// Exercises a search returns at most.
const MAX_SEARCH_RESULTS: usize = 40;

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct ProgressionParams {
    /// The id of the exercise, as "category:id", e.g. "4:21"
    exercise_id: String,
}

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct ExerciseProgressionParams {
    /// The id of the exercise, as "category:id", e.g. "4:21"
    exercise_id: String,
    /// Whether the app suggests load progressions for it
    enabled: Option<bool>,
    /// Range of reps it progresses through, increasing, e.g. "8-10-12": once the top is reached
    /// with a load, the next one starts back at the bottom
    reps: Option<String>,
    /// Load added on each progression, in the weight unit of the profile
    increment: Option<f32>,
}

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct ProgressionStatusParams {
    /// The id of the exercise, as "category:id", e.g. "4:21"
    exercise_id: String,
    /// Load it is at, in the weight unit of the profile
    weight: f32,
    /// Reps it is at with that load (of both sides for a unilateral exercise)
    reps: u16,
}

#[tool_router(router = exercises_router, vis = "pub(crate)")]
impl CoachServer {
    #[tool(
        annotations(read_only_hint = true),
        description = "Every exercise ever done or programmed: its id, name, personal record, \
                       whether an enabled workout programs it and whether it has a progression \
                       suggestion pending."
    )]
    async fn list_exercises(&self) -> Result<CallToolResult, McpError> {
        let exercises = self
            .pool
            .run_in_connection(async |conn| Ok(exercise_list(conn).await?))
            .await
            .map_err(internal)?;
        let units = self.units();
        json(
            &exercises
                .iter()
                .filter(|e| e.used || e.active)
                .map(|e| ExerciseSummaryOut {
                    id: format!("{}:{}", e.category, e.id),
                    name: units.exercise(e.category, e.id),
                    record: e.used.then(|| RecordOut {
                        weight: units.weight(e.weight),
                        reps: e.reps,
                        date: date(e.date),
                    }),
                    unilateral: e.unilateral,
                    in_active_workout: e.active,
                    progression_pending: e.progression,
                })
                .collect::<Vec<_>>(),
        )
    }

    #[tool(
        annotations(read_only_hint = true),
        description = "Searches the whole exercise catalog of the watches by name, done or not, to \
                       find the id of an exercise to program in a workout."
    )]
    async fn search_exercises(
        &self,
        Parameters(params): Parameters<SearchParams>,
    ) -> Result<CallToolResult, McpError> {
        let words: Vec<String> = fold(&params.query)
            .split_whitespace()
            .map(str::to_string)
            .collect();
        if words.is_empty() {
            return Err(McpError::invalid_params("Empty query", None));
        }
        let catalog = self
            .pool
            .run_in_connection(async |conn| Ok(exercises_catalog(conn).await?))
            .await
            .map_err(internal)?;
        let units = self.units();
        let mut out: Vec<CatalogExerciseOut> = catalog
            .iter()
            .flat_map(|(&category, exercises)| exercises.iter().map(move |e| (category, e)))
            .filter_map(|(category, e)| {
                let name = units.exercise(category, e.id);
                let english =
                    translate(&format!("exercise_{category}_{}", e.id), Languages::English);
                let names = fold(&format!("{name} {english}"));
                words
                    .iter()
                    .all(|w| names.contains(w.as_str()))
                    .then(|| CatalogExerciseOut {
                        id: format!("{category}:{}", e.id),
                        name,
                        primary_muscles: units.muscles(&e.primary_muscles),
                        secondary_muscles: units.muscles(&e.secondary_muscles),
                        zone_ids: e.zones.clone(),
                    })
            })
            .collect();
        out.sort_by(|a, b| {
            a.name
                .len()
                .cmp(&b.name.len())
                .then_with(|| a.name.cmp(&b.name))
        });
        out.truncate(MAX_SEARCH_RESULTS);
        json(&out)
    }

    #[tool(
        annotations(read_only_hint = true),
        description = "History of one exercise: its sets in each of the latest sessions, each with \
                       performancePct (the 1RM it estimates as a percentage of the best one in the 8 \
                       weeks up to the session, itself included) and \
                       its heart rate (average, max, min, at its start and at its end) when the \
                       times of the samples were recorded, its \
                       personal record, its progression settings (reps range and load increment) \
                       and where it stands (`progressionCurrent`, the highest load and reps \
                       programmed in the workouts with progression), muscles, notes and how it is loaded in each training zone (ids of the equipment of `get_equipment`)."
    )]
    async fn get_exercise_history(
        &self,
        Parameters(params): Parameters<ExerciseParams>,
    ) -> Result<CallToolResult, McpError> {
        let (category, id) = parse_exercise_id(&params.id)?;
        let details = self
            .pool
            .run_in_connection(async move |conn| {
                // The query panics on a missing exercise, so it is looked up first
                if Exercise::get(conn, category, id).await?.is_none() {
                    return Ok(None);
                }
                Ok(Some((
                    fetch_exercise_details(conn, category, id, None).await?,
                    ExerciseEquipment::get_by_exercise(conn, category, id).await?,
                )))
            })
            .await
            .map_err(internal)?
            .ok_or_else(|| {
                McpError::invalid_params(format!("No exercise with id {}", params.id), None)
            })?;
        let (details, loadings) = details;
        let current = exercises::get_progression_status(&self.pool, category, id)
            .await
            .map_err(internal)?;
        let units = self.units();

        // Keyed by "<workout>\n<activity>"
        let mut shown: Vec<_> = details
            .activities
            .iter()
            .filter_map(|(key, activity)| {
                let (workout, activity_id) = key.rsplit_once('\n')?;
                Some((activity_id.parse::<u32>().ok()?, workout, activity))
            })
            .collect();
        shown.sort_by_key(|(activity_id, ..)| std::cmp::Reverse(*activity_id));
        shown.truncate(params.sessions.unwrap_or(10));

        // The heart rate of each set needs every step of its activity, for where the next starts
        let dates: Vec<Value> = shown.iter().map(|(id, ..)| (*id).into()).collect();
        let heart_rates = self
            .pool
            .run_in_connection(async move |conn| {
                Ok(sets_heart_rate_by_activity(
                    &ActivityData::get_by_activities(conn, &dates).await?,
                    &ActivityStep::get_by_activities(conn, &dates).await?,
                ))
            })
            .await
            .map_err(internal)?;

        let sessions: Vec<ExerciseSessionOut> = shown
            .into_iter()
            .map(|(activity_id, workout, activity)| ExerciseSessionOut {
                date: date_time(activity_id),
                activity_id,
                workout: workout.to_string(),
                body_weight: activity.weight.map(|w| units.weight(w)),
                sets: units.sets(
                    &activity.series,
                    heart_rates.get(&activity_id).unwrap_or(&HashMap::new()),
                ),
            })
            .collect();

        json(&ExerciseHistoryOut {
            id: params.id.clone(),
            name: units.exercise(category, id),
            unilateral: details.unilateral,
            record: (details.pr_date > 0).then(|| RecordOut {
                weight: units.weight(details.weight),
                reps: details.reps,
                date: date(details.pr_date),
            }),
            progression_enabled: details.progression,
            progression_reps: details.reps_range,
            progression_increment: units.weight(details.prog_weight),
            progression_current: current.map(|c| LoadOut {
                weight: units.weight(to_kg(c.weight)),
                reps: c.reps,
            }),
            primary_muscles: units.muscles(&details.primary_muscles),
            secondary_muscles: units.muscles(&details.secondary_muscles),
            notes: details.notes,
            loadings: loadings
                .into_iter()
                .map(|l| units.loading(&l.into()))
                .collect(),
            sessions,
        })
    }

    #[tool(
        annotations(read_only_hint = true),
        description = "Load progression suggestions pending for the exercises with progression \
                       enabled: raising the load after reaching the top of the reps range, or a \
                       deload after a stall."
    )]
    async fn get_progression_suggestions(&self) -> Result<CallToolResult, McpError> {
        let suggestions = self
            .pool
            .run_in_connection(async |conn| Ok(progression_suggestions(conn).await?))
            .await
            .map_err(internal)?;
        let units = self.units();
        let mut out: Vec<ProgressionOut> = suggestions
            .iter()
            .map(|(&(category, id), s)| ProgressionOut {
                exercise_id: format!("{category}:{id}"),
                exercise: units.exercise(category, id),
                kind: if s.stall { "deload" } else { "increase" },
                weight: units.weight(to_kg(s.weight)),
                reps: s.reps,
            })
            .collect();
        out.sort_by(|a, b| a.exercise.cmp(&b.exercise));
        json(&out)
    }

    #[tool(
        description = "Applies the pending progression suggestion of an exercise, as \
                       `get_progression_suggestions` gives it: the workouts with progression get \
                       that load and reps, and are sent to the watch. The user confirms it in the \
                       app first."
    )]
    async fn apply_progression_suggestion(
        &self,
        Parameters(params): Parameters<ProgressionParams>,
    ) -> Result<CallToolResult, McpError> {
        let (category, id) = parse_exercise_id(&params.exercise_id)?;
        let suggestion = self
            .pool
            .run_in_connection(async |conn| Ok(progression_suggestions(conn).await?))
            .await
            .map_err(internal)?
            .remove(&(category, id))
            .ok_or_else(|| {
                invalid(format!(
                    "The exercise {} has no progression suggestion pending",
                    params.exercise_id
                ))
            })?;

        let current = exercises::get_progression_status(&self.pool, category, id)
            .await
            .map_err(internal)?;

        let units = self.units();
        let weight = units.weight(to_kg(suggestion.weight));
        let reps = suggestion.reps;
        let as_load = |s: &ProgressionSuggestion| load(&units, Some(to_kg(s.weight)), Some(s.reps));
        let header = translate_and_replace(
            if suggestion.stall {
                "confirm_progression_deload"
            } else {
                "confirm_progression_increase"
            },
            &[&bold(&units.exercise(category, id))],
            units.lang,
        );
        let detail = detail(
            &units,
            header,
            &[Change::new(
                units.text("progression"),
                current.as_ref().map_or(NONE.to_string(), as_load),
                as_load(&suggestion),
            )],
        );
        let Some(app) = self.confirm(detail).await else {
            return Ok(declined());
        };

        exercises::apply_progression_suggestion(
            &self.pool,
            &self.settings,
            &app.state::<ConnectHandle>(),
            &app.state::<MtpLock>(),
            category,
            id,
            suggestion,
        )
        .await
        .map_err(failed)?;
        self.changed(&app).await;
        json(&value!({
            "applied": true,
            "exercise": units.exercise(category, id),
            "weight": weight,
            "reps": reps,
        }))
    }

    #[tool(
        description = "Changes the progression settings of an exercise: whether the app suggests \
                       load progressions for it, its range of reps and the load added on each \
                       progression; what is left out stays as it is. Read them first with \
                       `get_exercise_history`. The workouts with percentage loads are sent again \
                       to the watch. The user confirms it in the app first."
    )]
    async fn set_exercise_progression(
        &self,
        Parameters(params): Parameters<ExerciseProgressionParams>,
    ) -> Result<CallToolResult, McpError> {
        let (category, id) = parse_exercise_id(&params.exercise_id)?;
        let reps = params
            .reps
            .as_deref()
            .map(|r| {
                parse_reps_range(r).ok_or_else(|| {
                    invalid(format!(
                        "Invalid reps range '{r}', expected increasing reps as \"8-10-12\""
                    ))
                })
            })
            .transpose()?;
        if params.increment.is_some_and(|w| w <= 0.0) {
            return Err(invalid("The increment must be over 0".into()));
        }
        let exercise = self
            .pool
            .run_in_connection(async move |conn| Ok(Exercise::get(conn, category, id).await?))
            .await
            .map_err(internal)?
            .ok_or_else(|| invalid(format!("No exercise with id {}", params.exercise_id)))?;

        let units = self.units();
        let unit = units.weight_unit();
        let enabled = params.enabled.filter(|&e| e != exercise.progression);
        let old_increment = units.weight(to_kg(exercise.weight));
        // Stored in tenths of a kg, as the app does
        let increment = params
            .increment
            .map(|w| from_kg(units.kg(w)))
            .filter(|&w| w != exercise.weight);
        let reps = reps.filter(|r| *r != exercise.reps);

        let on_off = |on: bool| units.text(if on { "enabled" } else { "disabled" });
        let mut changes = Vec::new();
        if let Some(enabled) = enabled {
            changes.push(Change::new(
                units.text("progression"),
                on_off(exercise.progression),
                on_off(enabled),
            ));
        }
        if let Some(reps) = &reps {
            changes.push(Change::new(
                units.text("reps_range"),
                exercise.reps.clone(),
                reps.clone(),
            ));
        }
        if let Some(increment) = increment {
            changes.push(Change::new(
                units.text("progression_increment"),
                format!("{old_increment} {unit}"),
                format!("{} {unit}", units.weight(to_kg(increment))),
            ));
        }
        if changes.is_empty() {
            return Err(invalid("The progression already is like that".into()));
        }
        let name = units.exercise(category, id);
        let header =
            translate_and_replace("confirm_exercise_progression", &[&bold(&name)], units.lang);
        let detail = detail(&units, header, &changes);
        let Some(app) = self.confirm(detail).await else {
            return Ok(declined());
        };

        if let Some(enabled) = enabled {
            exercises::set_exercise_progression(&self.pool, &self.settings, category, id, enabled)
                .await
                .map_err(failed)?;
        }
        if reps.is_some() || increment.is_some() {
            exercises::set_exercise_progression_parameters(
                &self.pool,
                &self.settings,
                &app.state::<ConnectHandle>(),
                &app.state::<MtpLock>(),
                (category, id),
                reps.as_deref().unwrap_or(&exercise.reps),
                to_kg(increment.unwrap_or(exercise.weight)),
            )
            .await
            .map_err(failed)?;
        }
        self.changed(&app).await;
        json(&value!({
            "updated": true,
            "exercise": name,
            "enabled": enabled.unwrap_or(exercise.progression),
            "reps": reps.unwrap_or(exercise.reps),
            "increment": units.weight(to_kg(increment.unwrap_or(exercise.weight))),
        }))
    }

    #[tool(
        description = "Sets where the progression of an exercise stands, its `progressionCurrent` \
                       of `get_exercise_history`: the workouts with progression get that load and \
                       reps, a heavier load raising the steps below it and a lighter one lowering \
                       those above it, and are sent to the watch. Only for an exercise an enabled \
                       workout with progression programs with a fixed load. The user confirms it \
                       in the app first."
    )]
    async fn set_progression_status(
        &self,
        Parameters(params): Parameters<ProgressionStatusParams>,
    ) -> Result<CallToolResult, McpError> {
        let (category, id) = parse_exercise_id(&params.exercise_id)?;
        if params.reps == 0 {
            return Err(invalid("The reps must be at least 1".into()));
        }
        if params.weight < 0.0 {
            return Err(invalid("The weight can't be negative".into()));
        }
        let current = exercises::get_progression_status(&self.pool, category, id)
            .await
            .map_err(internal)?
            .ok_or_else(|| {
                invalid(format!(
                    "No enabled workout with progression programs the exercise {} with a fixed \
                     load",
                    params.exercise_id
                ))
            })?;

        let units = self.units();
        let kg = units.kg(params.weight);
        if (from_kg(kg), params.reps) == (current.weight, current.reps) {
            return Err(invalid("The progression already is there".into()));
        }
        let name = units.exercise(category, id);
        let header =
            translate_and_replace("confirm_progression_status", &[&bold(&name)], units.lang);
        let detail = detail(
            &units,
            header,
            &[Change::new(
                units.text("progression"),
                load(&units, Some(to_kg(current.weight)), Some(current.reps)),
                load(&units, Some(kg), Some(params.reps)),
            )],
        );
        let Some(app) = self.confirm(detail).await else {
            return Ok(declined());
        };

        exercises::set_progression_status(
            &self.pool,
            &self.settings,
            &app.state::<ConnectHandle>(),
            &app.state::<MtpLock>(),
            category,
            id,
            kg,
            params.reps,
        )
        .await
        .map_err(failed)?;
        self.changed(&app).await;
        json(&value!({
            "updated": true,
            "exercise": name,
            "weight": units.weight(kg),
            "reps": params.reps,
        }))
    }
}

/// A range of reps as "8-10-12": at least two, each over the one before; `None` if it isn't one.
pub(crate) fn parse_reps_range(range: &str) -> Option<String> {
    let reps: Vec<u16> = range
        .split('-')
        .map(|r| r.trim().parse().ok())
        .collect::<Option<_>>()?;
    (reps.len() >= 2 && reps[0] > 0 && reps.windows(2).all(|w| w[1] > w[0])).then(|| {
        reps.iter()
            .map(u16::to_string)
            .collect::<Vec<_>>()
            .join("-")
    })
}

/// `text` in lower case and without accents, to compare names.
fn fold(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'ä' | 'â' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            c => c,
        })
        .collect()
}
