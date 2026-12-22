//! The tools that change the data of the profile. Each one asks the user to confirm the change in
//! the app, then makes it through the same logic as the UI, so the affected workouts are synced to
//! the watches, and tells the views to reload.

use std::collections::BTreeSet;

use rmcp::{
    ErrorData as McpError,
    handler::server::wrapper::Parameters,
    model::{CallToolResult, ContentBlock},
    schemars, tool, tool_router,
};
use serde::Deserialize;
use serde_json::json as value;
use tauri::{AppHandle, Manager};
use tauri_rs_ts_ipc::TsEvent;

use crate::{
    ConnectHandle, MtpLock,
    dao::{
        body_metric::BodyMetric,
        equipment::EquipmentKind,
        exercise::Exercise,
        exercise_equipment::ExerciseEquipment,
        user::{DailyActivity, Gender, User, UserKey, WeightGoal, parse_birth_date, parse_height},
        workout::Workout,
        workout_planning::WorkoutPlanning,
        workout_step::{StepType, WorkoutStep},
    },
    dto::{
        activities::{ActivityStepDto, ActivityUpdate},
        body_metrics::BodyMetricListItem,
        equipment::{EquipmentItem, EquipmentUpdate, ExerciseLoading},
        exercises::ProgressionSuggestion,
        prompts::{CONFIRM_ALL, DECLINE_ALL, PromptKind},
    },
    logic::{
        activities,
        assistant::helpers::state::Assistant,
        body_metrics, equipment,
        exercises::{self, helpers::progressions::progression_suggestions},
        garmin,
        prompts::helpers::requests::{Prompts, request_prompt},
        user,
        workouts::{self, helpers::queries::workout_details},
    },
    mcp::{
        audit::{self, Approval},
        confirm::{Change, NONE, activity_set, bold, detail, load, workout_sets},
        output::{Units, date, date_time, parse_date},
        server::{
            CoachServer, fetch_activities_details_checked, internal, invalid, json,
            parse_exercise_id,
        },
    },
    utils::{
        events::{
            ActivitiesAdded, BodyMetricsAdded, DataChanged, FinishLoading, ProgressionsAvailable,
            StartLoading, UserChanged,
        },
        time::today_local_midnight,
        translations::{translate, translate_and_replace},
        weight::{from_kg, to_kg},
    },
};

/// Longest a rest or timed step may last, in seconds, as in the workout editor.
const MAX_STEP_SECONDS: u32 = 60 * 60;

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct ProgressionParams {
    /// The id of the exercise, as "category:id", e.g. "4:21"
    exercise_id: String,
}

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct SaveWorkoutParams {
    /// The `id` of the workout to replace, as `list_workouts` gives it; leave it out to create one
    id: Option<u16>,
    /// The name of the workout, unique among the workouts
    name: String,
    /// Notes of the workout. Left out, an edited workout keeps its own
    notes: Option<String>,
    /// Whether the app suggests load progressions from its sessions. Defaults to true for a new
    /// workout; left out, an edited workout keeps its own
    progression: Option<bool>,
    /// Every step, in order: they replace those of an edited workout. Their indexes are their
    /// positions, from 0
    steps: Vec<StepParams>,
}

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StepParams {
    /// One of exercise, warmup, recovery, cooldown, rest, other or repeat
    kind: String,
    /// The exercise, as "category:id": required by an exercise step, optional for warmup,
    /// recovery, cooldown and other. Find ids with `search_exercises`
    exercise_id: Option<String>,
    /// Reps of the set. For a repeat step, how many times its block is done in all
    reps: Option<u16>,
    /// Duration in seconds, instead of reps. A rest without it lasts until the lap button
    seconds: Option<u32>,
    /// Load, in the weight unit of the profile
    weight: Option<f32>,
    /// Load as a percentage (1-100) of the estimated 1RM of the exercise, instead of `weight`
    one_rm_pct: Option<u8>,
    /// For a repeat step: the index of the first step of the block it repeats, which ends right
    /// before the repeat step
    repeat_from: Option<u16>,
    /// Notes shown on the watch. The app writes those of the exercises loaded with the gym
    /// equipment itself (plates per side)
    notes: Option<String>,
}

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct ScheduleParams {
    /// The `id` of the workout, as `list_workouts` gives it
    workout_id: u16,
    /// The days, as YYYY-MM-DD, from today on
    dates: Vec<String>,
}

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct UnscheduleParams {
    /// The `id` of the workout, as `list_workouts` gives it
    workout_id: u16,
    /// The day it is scheduled on, as YYYY-MM-DD, from today on
    date: String,
}

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct ActivityEditParams {
    /// The `id` of the activity, as `list_activities` gives it
    id: u32,
    /// Perceived effort of the session, 1-10; 0 clears it
    rpe: Option<u8>,
    /// How the user felt: 0 very weak, 1 weak, 2 normal, 3 strong, 4 very strong; -1 clears it
    feeling: Option<i8>,
    /// Notes of the activity, replacing the current ones; empty clears them
    notes: Option<String>,
}

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct ActivitySetsParams {
    /// The `id` of the activity, as `list_activities` gives it
    id: u32,
    /// The sets to change; the others stay as they are
    sets: Vec<SetEditParams>,
}

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct SetEditParams {
    /// The `index` of the set, as `get_activity` gives it
    index: u8,
    /// The exercise done, as "category:id", if it was another one. Find ids with
    /// `search_exercises`
    exercise_id: Option<String>,
    /// Reps done
    reps: Option<u16>,
    /// Load lifted, in the weight unit of the profile
    weight: Option<f32>,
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

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct SyncParams {
    /// Whether to import the activities. Defaults to true
    activities: Option<bool>,
    /// Whether to import the body measures. Defaults to true
    body_metrics: Option<bool>,
}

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

#[tool_router(router = write_router, vis = "pub(crate)")]
impl CoachServer {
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
        description = "Creates a workout, or replaces the name, notes and steps of one, and sends \
                       it to the watch. Read the workout with `get_workout` before editing it, and \
                       send all its steps, changed or not. Sets are usually an exercise step and a \
                       rest step wrapped by a repeat step. Loads must be possible with the gym \
                       equipment: the result tells what can't be loaded. The user confirms it in \
                       the app first."
    )]
    async fn save_workout(
        &self,
        Parameters(params): Parameters<SaveWorkoutParams>,
    ) -> Result<CallToolResult, McpError> {
        let units = self.units();
        let name = params.name.trim().to_string();
        if name.is_empty() {
            return Err(invalid("The workout needs a name".into()));
        }
        let steps = build_steps(&units, &params.steps)?;
        let exercises: BTreeSet<(u16, u16)> =
            steps.iter().filter_map(|s| s.ex_cat.zip(s.ex_id)).collect();

        let edit_id = params.id;
        let (stored, missing) = self
            .pool
            .run_in_connection(async move |conn| {
                // With its steps, to show what changes
                let stored = match edit_id {
                    Some(id) => match Workout::get(conn, id).await? {
                        Some(workout) => Some(Workout {
                            steps: workout_details(conn, id).await?.steps,
                            ..workout
                        }),
                        None => None,
                    },
                    None => None,
                };
                let mut missing = Vec::new();
                for &(category, id) in &exercises {
                    if Exercise::get(conn, category, id).await?.is_none() {
                        missing.push(format!("{category}:{id}"));
                    }
                }
                Ok((stored, missing))
            })
            .await
            .map_err(internal)?;
        if !missing.is_empty() {
            return Err(invalid(format!(
                "Unknown exercises: {}. Find them with `search_exercises`",
                missing.join(", ")
            )));
        }
        let before = stored.clone();
        let workout = match (edit_id, stored) {
            (Some(id), None) => return Err(invalid(format!("No workout with id {id}"))),
            (Some(_), Some(stored)) => Workout {
                name: name.clone(),
                notes: params.notes.clone().or(stored.notes.clone()),
                progression: params.progression.unwrap_or(stored.progression),
                steps,
                ..stored
            },
            (None, _) => Workout {
                id: 0,
                name: name.clone(),
                enabled: true,
                notes: params.notes.clone(),
                connect_id: None,
                connect_created_time: None,
                progression: params.progression.unwrap_or(true),
                auto_notes: true,
                steps,
            },
        };

        let detail = workout_detail(&units, &workout, before.as_ref());
        let Some(app) = self.confirm(detail).await else {
            return Ok(declined());
        };

        workouts::save_workout(
            &self.pool,
            &self.settings,
            &app.state::<ConnectHandle>(),
            &app.state::<MtpLock>(),
            edit_id.is_some(),
            workout,
        )
        .await
        .map_err(failed)?;
        self.changed(&app).await;

        let lookup = name.clone();
        let (id, issues) = self
            .pool
            .run_in_connection(async move |conn| {
                let id = Workout::get_id(conn, &lookup).await?;
                let issues = match id {
                    Some(id) => workout_details(conn, id).await?.loading_issues,
                    None => Vec::new(),
                };
                Ok((id, issues))
            })
            .await
            .map_err(internal)?;
        let issues: Vec<_> = issues.iter().map(|i| units.loading_issue(i)).collect();
        json(&value!({ "saved": true, "id": id, "name": name, "loadingIssues": issues }))
    }

    #[tool(
        description = "Schedules a workout on some days, which are sent to the watch and Garmin \
                       Connect. Days that already have it are skipped. The user confirms it in the \
                       app first."
    )]
    async fn schedule_workout(
        &self,
        Parameters(params): Parameters<ScheduleParams>,
    ) -> Result<CallToolResult, McpError> {
        let today = today_local_midnight().unwrap_or_default();
        let mut dates = BTreeSet::new();
        for day in &params.dates {
            let date = parse_date(day).map_err(invalid)?;
            if date < today {
                return Err(invalid(format!("{day} is in the past")));
            }
            dates.insert(date);
        }
        if dates.is_empty() {
            return Err(invalid("No days given".into()));
        }
        let workout = self.workout_name(params.workout_id).await?;

        let units = self.units();
        let days: Vec<String> = dates.iter().map(|&d| date(d)).collect();
        let detail = translate_and_replace(
            "confirm_schedule",
            &[&bold(&workout), &bold(&days.join(", "))],
            units.lang,
        );
        let Some(app) = self.confirm(detail).await else {
            return Ok(declined());
        };

        workouts::add_planned_workout(
            &self.pool,
            &self.settings,
            &app.state::<ConnectHandle>(),
            &app.state::<MtpLock>(),
            dates.into_iter().collect(),
            params.workout_id,
        )
        .await
        .map_err(failed)?;
        self.changed(&app).await;
        json(&value!({ "scheduled": true, "workout": workout, "dates": days }))
    }

    #[tool(
        description = "Removes a workout from the schedule on a day from today on, not done yet; \
                       the watch and Garmin Connect are updated. The user confirms it in the app \
                       first."
    )]
    async fn unschedule_workout(
        &self,
        Parameters(params): Parameters<UnscheduleParams>,
    ) -> Result<CallToolResult, McpError> {
        let day = parse_date(&params.date).map_err(invalid)?;
        let workout_id = params.workout_id;
        let entry = self
            .pool
            .run_in_connection(async move |conn| {
                Ok(WorkoutPlanning::get(conn, day, workout_id).await?)
            })
            .await
            .map_err(internal)?
            .ok_or_else(|| {
                invalid(format!(
                    "The workout {workout_id} is not scheduled on {}",
                    params.date
                ))
            })?;
        if entry.activity.is_some() || day < today_local_midnight().unwrap_or_default() {
            return Err(invalid(
                "Past or done scheduled workouts are kept as a record".into(),
            ));
        }
        let workout = self.workout_name(workout_id).await?;

        let units = self.units();
        let detail = translate_and_replace(
            "confirm_unschedule",
            &[&bold(&workout), &bold(&date(day))],
            units.lang,
        );
        let Some(app) = self.confirm(detail).await else {
            return Ok(declined());
        };

        workouts::remove_planned_workout(
            &self.pool,
            &self.settings,
            &app.state::<ConnectHandle>(),
            &app.state::<MtpLock>(),
            day,
            workout_id,
        )
        .await
        .map_err(failed)?;
        self.changed(&app).await;
        json(&value!({ "unscheduled": true, "workout": workout, "date": date(day) }))
    }

    #[tool(
        description = "Sets the perceived effort (RPE), the feeling or the notes of an activity; \
                       what is left out stays as it is. The changes go to Garmin Connect too. The \
                       user confirms them in the app first."
    )]
    async fn update_activity(
        &self,
        Parameters(params): Parameters<ActivityEditParams>,
    ) -> Result<CallToolResult, McpError> {
        let rpe = match params.rpe {
            None => None,
            Some(0) => Some(None),
            Some(rpe @ 1..=10) => Some(Some(rpe)),
            Some(rpe) => return Err(invalid(format!("RPE {rpe} out of 1-10"))),
        };
        let feeling = match params.feeling {
            None => None,
            Some(-1) => Some(None),
            Some(feeling @ 0..=4) => Some(Some(feeling as u8)),
            Some(feeling) => return Err(invalid(format!("Feeling {feeling} out of 0-4"))),
        };
        let notes = params.notes.map(|n| n.trim().to_string());
        if rpe.is_none() && feeling.is_none() && notes.is_none() {
            return Err(invalid("Nothing to change".into()));
        }
        let id = params.id;
        let details = self
            .pool
            .run_in_connection(async move |conn| {
                Ok(fetch_activities_details_checked(conn, id).await?)
            })
            .await
            .map_err(internal)?
            .ok_or_else(|| invalid(format!("No activity with id {id}")))?;
        let name = details.name.clone();

        let units = self.units();
        let rpe_text = |rpe: Option<u8>| rpe.map_or(NONE.to_string(), |r| r.to_string());
        let feeling_text = |feeling: Option<u8>| {
            feeling.map_or(NONE.to_string(), |f| units.text(&format!("feeling_{f}")))
        };
        let notes_text = |notes: &str| {
            if notes.trim().is_empty() {
                NONE.to_string()
            } else {
                notes.to_string()
            }
        };
        let mut changes = Vec::new();
        if let Some(rpe) = rpe {
            changes.push(Change::new(
                units.text("rpe"),
                rpe_text(details.rpe),
                rpe_text(rpe),
            ));
        }
        if let Some(feeling) = feeling {
            changes.push(Change::new(
                units.text("feeling"),
                feeling_text(details.feeling),
                feeling_text(feeling),
            ));
        }
        if let Some(notes) = &notes {
            changes.push(Change::new(
                units.text("notes"),
                notes_text(&details.notes),
                notes_text(notes),
            ));
        }
        let header = translate_and_replace(
            "confirm_activity",
            &[&bold(&name), &bold(&date_time(id))],
            units.lang,
        );
        let detail = detail(&units, header, &changes);
        let Some(app) = self.confirm(detail).await else {
            return Ok(declined());
        };

        let connect = app.state::<ConnectHandle>();
        if let Some(rpe) = rpe {
            activities::set_activity_rpe(&self.pool, &connect, &self.settings, id, rpe)
                .await
                .map_err(failed)?;
        }
        if let Some(feeling) = feeling {
            activities::set_activity_feeling(&self.pool, &connect, &self.settings, id, feeling)
                .await
                .map_err(failed)?;
        }
        if let Some(notes) = notes {
            activities::save_activity_notes(
                &self.pool,
                &self.settings,
                &connect,
                &app.state::<MtpLock>(),
                id,
                Some(notes),
            )
            .await
            .map_err(failed)?;
        }
        self.changed(&app).await;
        json(&value!({ "updated": true, "activity": name }))
    }

    #[tool(
        description = "Corrects sets of an activity already done: the exercise, reps or load of \
                       each set, by its `index` from `get_activity`; what is left out stays as it \
                       is. Records, 1RM and progression suggestions are recalculated, and the \
                       changes go to Garmin Connect and the watch. The user confirms them in the \
                       app first."
    )]
    async fn update_activity_sets(
        &self,
        Parameters(params): Parameters<ActivitySetsParams>,
    ) -> Result<CallToolResult, McpError> {
        if params.sets.is_empty() {
            return Err(invalid("Nothing to change".into()));
        }
        let id = params.id;
        let details = self
            .pool
            .run_in_connection(async move |conn| {
                Ok(fetch_activities_details_checked(conn, id).await?)
            })
            .await
            .map_err(internal)?
            .ok_or_else(|| invalid(format!("No activity with id {id}")))?;

        let units = self.units();
        let mut sets: Vec<ActivityStepDto> = Vec::with_capacity(params.sets.len());
        let mut changes = Vec::with_capacity(params.sets.len());
        for edit in &params.sets {
            let index = edit.index;
            let error = |msg: &str| Err(invalid(format!("Set {index}: {msg}")));
            if sets.iter().any(|s| s.idx == index) {
                return error("changed twice");
            }
            let Some(current) = details.steps.iter().find(|s| s.idx == index) else {
                return error("no such set");
            };
            if current.ex_cat.is_none() && current.kind != StepType::Exercise {
                return error("not a working set");
            }
            let mut set = current.clone();
            if let Some(exercise) = &edit.exercise_id {
                let (category, ex_id) = parse_exercise_id(exercise)?;
                let known = self
                    .pool
                    .run_in_connection(async move |conn| {
                        Ok(Exercise::get(conn, category, ex_id).await?.is_some())
                    })
                    .await
                    .map_err(internal)?;
                if !known {
                    return error(&format!("no exercise with id {exercise}"));
                }
                set.ex_cat = Some(category);
                set.ex_id = Some(ex_id);
            }
            if let Some(reps) = edit.reps {
                set.reps = Some(reps);
            }
            match edit.weight {
                Some(w) if w < 0.0 => return error("weight can't be negative"),
                // Stored in tenths of a kg, as the app does
                Some(w) => set.weight = Some(to_kg(from_kg(units.kg(w)))),
                None => {}
            }
            if set.ex_cat == current.ex_cat
                && set.ex_id == current.ex_id
                && set.reps == current.reps
                && set.weight == current.weight
            {
                continue;
            }
            // Numbered as the sets table of the activity does
            let number = details
                .steps
                .iter()
                .filter(|s| s.ex_cat.is_some() || s.kind == StepType::Exercise)
                .position(|s| s.idx == index)
                .map_or(index.into(), |p| p + 1);
            changes.push(Change::new(
                format!("{} {number}", units.text("set")),
                activity_set(&units, current),
                activity_set(&units, &set),
            ));
            sets.push(set);
        }
        if sets.is_empty() {
            return Err(invalid("The sets already are like that".into()));
        }

        let header = translate_and_replace(
            "confirm_activity_sets",
            &[&bold(&details.name), &bold(&date_time(id))],
            units.lang,
        );
        let detail = detail(&units, header, &changes);
        let Some(app) = self.confirm(detail).await else {
            return Ok(declined());
        };

        let changed = sets.len();
        activities::save_activity_sets(
            &self.pool,
            &self.settings,
            &app.state::<ConnectHandle>(),
            &app.state::<MtpLock>(),
            &app,
            ActivityUpdate {
                timestamp: id,
                sets,
            },
        )
        .await
        .map_err(failed)?;
        self.changed(&app).await;
        json(&value!({ "updated": true, "activity": details.name, "sets": changed }))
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
            let gender = Gender::try_from(value.trim()).map_err(invalid)?;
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
            let activity = DailyActivity::try_from(value.trim()).map_err(invalid)?;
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
            let goal = WeightGoal::try_from(value.trim()).map_err(invalid)?;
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
        let Some(app) = self.confirm(detail).await else {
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

    #[tool(
        description = "Imports from Garmin Connect the recent activities and the body measures not \
                       stored yet, as the sync buttons of the app do. It only adds what is new, so \
                       it doesn't ask the user to confirm. Needs the user logged in to Connect in \
                       the app."
    )]
    async fn sync_from_connect(
        &self,
        Parameters(params): Parameters<SyncParams>,
    ) -> Result<CallToolResult, McpError> {
        let (activities, body_metrics) = (
            params.activities.unwrap_or(true),
            params.body_metrics.unwrap_or(true),
        );
        if !activities && !body_metrics {
            return Err(invalid("Nothing to sync".into()));
        }
        let connect = self.app.state::<ConnectHandle>();
        if connect.logged_user().is_none() {
            return Err(invalid(
                "The user is not logged in to Garmin Connect: they log in from their profile in \
                 the app"
                    .into(),
            ));
        }

        let app = &self.app;
        let _ = StartLoading.emit(app);
        let imported_activities = if activities {
            Some(
                garmin::import_from_connect(
                    &self.pool,
                    &self.settings,
                    &connect,
                    &app.state::<MtpLock>(),
                    app,
                )
                .await,
            )
        } else {
            None
        };
        let imported_metrics = if body_metrics {
            Some(garmin::import_weight_from_connect(&self.pool, &self.settings, &connect).await)
        } else {
            None
        };
        let _ = FinishLoading.emit(app);

        if let Some(Ok(1..)) = imported_activities {
            let _ = ActivitiesAdded.emit(app);
        }
        if let Some(Ok(1..)) = imported_metrics {
            let _ = BodyMetricsAdded.emit(app);
        }
        self.changed(app).await;
        // Each import failed on its own, which the app notified
        let outcome = |res: Option<Result<usize, String>>| match res {
            None => value!(null),
            Some(Ok(count)) => value!({ "imported": count }),
            Some(Err(e)) => value!({ "error": e }),
        };
        json(&value!({
            "activities": outcome(imported_activities),
            "bodyMetrics": outcome(imported_metrics),
        }))
    }
}

impl CoachServer {
    /// Asks the user to approve the change `detail` describes, returning the app to make it with if
    /// they do.
    /// Approved without asking if the user accepted every change of the question.
    async fn confirm(&self, detail: String) -> Option<AppHandle> {
        let app = self.app.clone();
        let assistant = app.state::<Assistant>();
        match assistant.answer_all() {
            Some(true) => {
                audit::confirmation(Approval::ApprovedWithAll, &detail);
                return Some(app);
            }
            Some(false) => {
                audit::confirmation(Approval::DeclinedWithAll, &detail);
                return None;
            }
            None => {}
        }
        let answer = request_prompt(
            &app.state::<Prompts>(),
            &app,
            PromptKind::Confirm,
            None,
            Some(detail.clone()),
        )
        .await;
        let Some(answer) = answer else {
            audit::confirmation(Approval::Declined, &detail);
            return None;
        };
        if answer.iter().any(|a| a == DECLINE_ALL) {
            assistant.set_answer_all(false);
            audit::confirmation(Approval::Declined, &detail);
            return None;
        }
        audit::confirmation(Approval::Approved, &detail);
        if answer.iter().any(|a| a == CONFIRM_ALL) {
            assistant.set_answer_all(true);
        }
        Some(app)
    }

    /// Tells the views of `app` to reload the data, after a change.
    async fn changed(&self, app: &AppHandle) {
        let any_progression = exercises::available_any_progression_suggestions(&self.pool).await;
        let _ = ProgressionsAvailable(any_progression).emit(app);
        let _ = DataChanged.emit(app);
    }

    async fn workout_name(&self, id: u16) -> Result<String, McpError> {
        self.pool
            .run_in_connection(async move |conn| Ok(Workout::get(conn, id).await?))
            .await
            .map_err(internal)?
            .map(|w| w.name)
            .ok_or_else(|| invalid(format!("No workout with id {id}")))
    }
}

/// The steps of a workout from those of `save_workout`, checked as the workout editor does.
pub(crate) fn build_steps(
    units: &Units,
    params: &[StepParams],
) -> Result<Vec<WorkoutStep>, McpError> {
    if params.is_empty() {
        return Err(invalid("The workout needs some step".into()));
    }
    let mut steps = Vec::with_capacity(params.len());
    for (idx, p) in params.iter().enumerate() {
        let idx = idx as u16;
        let error = |msg: &str| Err(invalid(format!("Step {idx}: {msg}")));
        let kind = match p.kind.trim().to_lowercase().as_str() {
            "exercise" => StepType::Exercise,
            "warmup" => StepType::Warmup,
            "recovery" => StepType::Recovery,
            "cooldown" => StepType::Cooldown,
            "rest" => StepType::Rest,
            "other" => StepType::Other,
            "repeat" => StepType::Repeat,
            other => return error(&format!("unknown kind '{other}'")),
        };
        if p.seconds.is_some_and(|s| s == 0 || s > MAX_STEP_SECONDS) {
            return error(&format!("seconds must be 1-{MAX_STEP_SECONDS}"));
        }
        let notes = p
            .notes
            .as_deref()
            .map(str::trim)
            .filter(|n| !n.is_empty())
            .map(str::to_string);
        let mut step = WorkoutStep {
            workout: 0,
            idx,
            kind: kind.clone(),
            ex_cat: None,
            ex_id: None,
            reps: None,
            weight: None,
            one_rm_pct: None,
            time: None,
            begin_idx: None,
            notes: None,
            exercise: None,
        };
        match kind {
            StepType::Repeat => {
                let Some(from) = p.repeat_from.filter(|&from| from < idx) else {
                    return error("a repeat needs `repeatFrom`, a step before it");
                };
                if steps
                    .get(usize::from(from))
                    .is_some_and(|s: &WorkoutStep| s.kind == StepType::Repeat)
                {
                    return error("`repeatFrom` can't be a repeat step");
                }
                let Some(times) = p.reps.filter(|&r| r >= 1) else {
                    return error("a repeat needs `reps`, the times its block is done");
                };
                step.begin_idx = Some(from);
                step.reps = Some(Some(times));
            }
            StepType::Rest => {
                step.time = p.seconds.map(Some);
                step.notes = notes;
            }
            _ => {
                match &p.exercise_id {
                    Some(id) => {
                        let (category, id) = parse_exercise_id(id)?;
                        step.ex_cat = Some(category);
                        step.ex_id = Some(id);
                    }
                    None if kind == StepType::Exercise => return error("needs `exerciseId`"),
                    None => {}
                }
                if p.reps == Some(0) {
                    return error("reps must be at least 1");
                }
                step.reps = p.reps.map(Some);
                step.time = p.seconds.map(Some);
                match (p.one_rm_pct, p.weight) {
                    (Some(pct), _) if !(1..=100).contains(&pct) => {
                        return error("oneRmPct must be 1-100");
                    }
                    (Some(_), _) if step.ex_cat.is_none() => {
                        return error("oneRmPct needs an exercise");
                    }
                    // Resolved by the app from the 1RM when saved
                    (Some(pct), _) => step.one_rm_pct = Some(pct),
                    (None, Some(w)) if w < 0.0 => return error("weight can't be negative"),
                    (None, Some(w)) if w > 0.0 => step.weight = Some(from_kg(units.kg(w))),
                    (None, _) => {}
                }
                step.notes = notes;
            }
        }
        steps.push(step);
    }
    Ok(steps)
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

/// What saving `workout` changes: everything for a new one, else what differs from `before`, the
/// workout as stored, the sets of each exercise among it.
fn workout_detail(units: &Units, workout: &Workout, before: Option<&Workout>) -> String {
    let exercise = |key: (u16, u16)| units.exercise(key.0, key.1);
    let notes = |notes: &Option<String>| {
        notes
            .as_deref()
            .map(str::trim)
            .filter(|n| !n.is_empty())
            .unwrap_or(NONE)
            .to_string()
    };
    let on_off = |on: bool| units.text(if on { "enabled" } else { "disabled" });
    let sets = workout_sets(units, &workout.steps);
    let Some(before) = before else {
        let header = translate_and_replace(
            "confirm_workout_create",
            &[&bold(&workout.name)],
            units.lang,
        );
        let mut changes: Vec<Change> = sets
            .into_iter()
            .map(|(key, sets)| Change::added(exercise(key), sets))
            .collect();
        if workout.notes.is_some() {
            changes.push(Change::added(units.text("notes"), notes(&workout.notes)));
        }
        changes.push(Change::added(
            units.text("progression"),
            on_off(workout.progression),
        ));
        return detail(units, header, &changes);
    };

    let header = translate_and_replace("confirm_workout_edit", &[&bold(&before.name)], units.lang);
    let mut changes = Vec::new();
    if workout.name != before.name {
        changes.push(Change::new(
            units.text("name"),
            before.name.clone(),
            workout.name.clone(),
        ));
    }
    if notes(&workout.notes) != notes(&before.notes) {
        changes.push(Change::new(
            units.text("notes"),
            notes(&before.notes),
            notes(&workout.notes),
        ));
    }
    if workout.progression != before.progression {
        changes.push(Change::new(
            units.text("progression"),
            on_off(before.progression),
            on_off(workout.progression),
        ));
    }
    let old_sets = workout_sets(units, &before.steps);
    let find = |list: &[((u16, u16), String)], key| {
        list.iter()
            .find(|(k, _)| *k == key)
            .map_or(NONE.to_string(), |(_, s)| s.clone())
    };
    // In the new order, then those taken out
    let keys = sets.iter().map(|(k, _)| *k).chain(
        old_sets
            .iter()
            .map(|(k, _)| *k)
            .filter(|k| !sets.iter().any(|(n, _)| n == k)),
    );
    for key in keys {
        let (old, new) = (find(&old_sets, key), find(&sets, key));
        if old != new {
            changes.push(Change::new(exercise(key), old, new));
        }
    }
    // Only rests, notes or order changed: nothing above shows it
    if changes.is_empty() {
        changes.push(Change::new(
            units.text("steps"),
            before.steps.len().to_string(),
            workout.steps.len().to_string(),
        ));
    }
    detail(units, header, &changes)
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

/// The error of a change the app could not make; it also notified the user.
fn failed(e: String) -> McpError {
    McpError::internal_error(e, None)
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

/// The answer when the user does not approve a change.
fn declined() -> CallToolResult {
    CallToolResult::error(vec![ContentBlock::text(
        "The user declined the change in the app: nothing was changed.",
    )])
}
