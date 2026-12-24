//! The tools on the workouts and their schedule.

use std::collections::{BTreeSet, HashMap};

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
        exercises::Exercise,
        workouts::{
            Workout,
            planning::WorkoutPlanning,
            step::{StepType, WorkoutStep},
        },
    },
    logic::workouts::{
        self,
        helpers::queries::{planned_workouts, workout_details, workout_list},
    },
    mcp::{
        confirm::{Change, NONE, bold, detail, workout_sets},
        output::{
            PlanOut, Units, WorkoutOut, WorkoutSessionOut, WorkoutStepOut, WorkoutSummaryOut, date,
            date_time, minutes, parse_date, step_kind,
        },
        server::{CoachServer, declined, failed, internal, invalid, json},
        tools::{RangeParams, parse_exercise_id, range},
    },
    utils::{
        time::today_local_midnight,
        translations::translate_and_replace,
        weight::{from_kg, to_kg},
    },
};

/// Longest a rest or timed step may last, in seconds, as in the workout editor.
const MAX_STEP_SECONDS: u32 = 60 * 60;

#[derive(Deserialize, schemars::JsonSchema)]
pub(super) struct WorkoutParams {
    /// The `id` of a workout, as `list_workouts` gives it
    id: u16,
    /// How many of the latest sessions to return. Defaults to 10
    sessions: Option<usize>,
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
    /// The `id` of the training zone it is done at, as `get_equipment_zones` gives it, or 0 for none.
    /// The app writes the plate notes for its equipment, and none without a zone. Left out, an edited
    /// workout keeps its own and a new one has none
    zone_id: Option<u16>,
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
    /// equipment itself (plates per side) if the workout has a zone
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
pub(super) struct RescheduleParams {
    /// The `id` of the workout, as `list_workouts` gives it
    workout_id: u16,
    /// The day it is scheduled on, as YYYY-MM-DD
    date: String,
    /// The day to do it instead, as YYYY-MM-DD, from today on
    new_date: String,
}

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct WorkoutStatusParams {
    /// The `id` of the workout, as `list_workouts` gives it
    id: u16,
    /// Whether it is on the watch and Garmin Connect, to be done; a disabled one is kept with its
    /// history, off the watch
    enabled: Option<bool>,
    /// Whether the app suggests load progressions from its sessions and applies them to it
    progression: Option<bool>,
}

impl CoachServer {
    /// The name of the workout `id`, an error if there is none.
    pub(super) async fn workout_name(&self, id: u16) -> Result<String, McpError> {
        self.pool
            .run_in_connection(async move |conn| Ok(Workout::get(conn, id).await?))
            .await
            .map_err(internal)?
            .map(|w| w.name)
            .ok_or_else(|| invalid(format!("No workout with id {id}")))
    }
}

#[tool_router(router = workouts_router, vis = "pub(crate)")]
impl CoachServer {
    #[tool(
        annotations(read_only_hint = true),
        description = "The workouts (routines) of the profile: whether enabled, how many sessions \
                       followed them, their average duration and the latest one."
    )]
    async fn list_workouts(&self) -> Result<CallToolResult, McpError> {
        let workouts = self
            .pool
            .run_in_connection(async |conn| Ok(workout_list(conn).await?))
            .await
            .map_err(internal)?;
        json(
            &workouts
                .iter()
                .map(|w| WorkoutSummaryOut {
                    id: w.id,
                    name: w.name.clone(),
                    enabled: w.enabled,
                    sessions: w.activities,
                    avg_minutes: minutes(w.avg_time),
                    last_session: w.latest_activity.map(date),
                })
                .collect::<Vec<_>>(),
        )
    }

    #[tool(
        annotations(read_only_hint = true),
        description = "One workout: its steps in order (exercise, reps, load or percentage of 1RM, \
                       rests, repeats, notes), muscles, what of it can't be loaded with the gym \
                       equipment, and its latest sessions with their volume and duration."
    )]
    async fn get_workout(
        &self,
        Parameters(params): Parameters<WorkoutParams>,
    ) -> Result<CallToolResult, McpError> {
        let id = params.id;
        let details = self
            .pool
            .run_in_connection(async move |conn| {
                // The query panics on a missing workout, so it is looked up first
                if Workout::get(conn, id).await?.is_none() {
                    return Ok(None);
                }
                Ok(Some(workout_details(conn, id).await?))
            })
            .await
            .map_err(internal)?
            .ok_or_else(|| McpError::invalid_params(format!("No workout with id {id}"), None))?;
        let units = self.units();
        let mut sessions: Vec<WorkoutSessionOut> = details
            .activities
            .iter()
            .filter(|a| !a.hide_stats)
            .map(|a| WorkoutSessionOut {
                date: date_time(a.date),
                activity_id: a.date,
                minutes: minutes(a.time),
                volume: units.weight(a.volume),
                reps: a.reps,
            })
            .collect();
        sessions.sort_by_key(|s| std::cmp::Reverse(s.activity_id));
        sessions.truncate(params.sessions.unwrap_or(10));

        json(&WorkoutOut {
            id: details.id,
            name: details.name,
            enabled: details.enabled,
            progression: details.progression,
            zone_id: details.zone,
            notes: details.notes,
            primary_muscles: units.muscles(&details.primary_muscles),
            secondary_muscles: units.muscles(&details.secondary_muscles),
            steps: details
                .steps
                .iter()
                .map(|s| WorkoutStepOut {
                    index: s.idx,
                    kind: step_kind(&s.kind),
                    exercise_id: s.ex_cat.zip(s.ex_id).map(|(c, i)| format!("{c}:{i}")),
                    exercise: s.ex_cat.zip(s.ex_id).map(|(c, i)| units.exercise(c, i)),
                    reps: s.reps.flatten(),
                    weight: s.weight.map(|w| units.weight(to_kg(w))),
                    one_rm_pct: s.one_rm_pct,
                    seconds: s.time.flatten(),
                    repeat_from: s.begin_idx,
                    notes: s.notes.clone(),
                })
                .collect(),
            loading_issues: details
                .loading_issues
                .iter()
                .map(|i| units.loading_issue(i))
                .collect(),
            recent_sessions: sessions,
        })
    }

    #[tool(
        annotations(read_only_hint = true),
        description = "The workouts scheduled in a range of days, oldest first, and the activity \
                       that fulfilled each one, if done."
    )]
    async fn get_schedule(
        &self,
        Parameters(params): Parameters<RangeParams>,
    ) -> Result<CallToolResult, McpError> {
        let (from, to) = range(&params.from, &params.to, 30)?;
        let (plans, workouts) = self
            .pool
            .run_in_connection(async |conn| {
                Ok((planned_workouts(conn).await?, workout_list(conn).await?))
            })
            .await
            .map_err(internal)?;
        let names: HashMap<u16, String> = workouts.into_iter().map(|w| (w.id, w.name)).collect();
        let mut out: Vec<PlanOut> = plans
            .iter()
            .filter(|p| p.date >= from && p.date <= to)
            .map(|p| PlanOut {
                date: date(p.date),
                workout_id: p.workout,
                workout: names.get(&p.workout).cloned().unwrap_or_default(),
                done_activity_id: p.activity,
            })
            .collect();
        out.sort_by(|a, b| a.date.cmp(&b.date));
        json(&out)
    }

    #[tool(
        description = "Creates a workout, or replaces the name, notes, zone and steps of one, and sends \
                       it to the watch. Read the workout with `get_workout` before editing it, and \
                       send all its steps, changed or not. Sets are usually an exercise step and a \
                       rest step wrapped by a repeat step. Loads must be possible with the \
                       equipment of its training zone: the result tells what can't be loaded. The user confirms it in \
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
        let zone = match params.zone_id {
            Some(0) => None,
            Some(id) => {
                self.zone_name(id).await?;
                Some(id)
            }
            None => stored.as_ref().and_then(|workout| workout.zone),
        };
        let before = stored.clone();
        let workout = match (edit_id, stored) {
            (Some(id), None) => return Err(invalid(format!("No workout with id {id}"))),
            (Some(_), Some(stored)) => Workout {
                name: name.clone(),
                notes: params.notes.clone().or(stored.notes.clone()),
                progression: params.progression.unwrap_or(stored.progression),
                zone,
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
                zone,
                deleted: false,
                steps,
            },
        };

        let mut zones = HashMap::new();
        for id in [workout.zone, before.as_ref().and_then(|w| w.zone)]
            .into_iter()
            .flatten()
        {
            zones.insert(id, self.zone_name(id).await?);
        }
        let detail = workout_detail(&units, &workout, before.as_ref(), &zones);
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
        let Some(app) = self.confirm_deletion(detail).await else {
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
        description = "Moves a scheduled workout not done yet to another day; the watch and Garmin \
                       Connect are updated. One missed on a past day is kept there as a record and \
                       scheduled again on the new day. The user confirms it in the app first."
    )]
    async fn reschedule_workout(
        &self,
        Parameters(params): Parameters<RescheduleParams>,
    ) -> Result<CallToolResult, McpError> {
        let day = parse_date(&params.date).map_err(invalid)?;
        let new_day = parse_date(&params.new_date).map_err(invalid)?;
        if new_day < today_local_midnight().unwrap_or_default() {
            return Err(invalid(format!("{} is in the past", params.new_date)));
        }
        let workout_id = params.workout_id;
        let (entry, existing) = self
            .pool
            .run_in_connection(async move |conn| {
                Ok((
                    WorkoutPlanning::get(conn, day, workout_id).await?,
                    WorkoutPlanning::get(conn, new_day, workout_id).await?,
                ))
            })
            .await
            .map_err(internal)?;
        let entry = entry.ok_or_else(|| {
            invalid(format!(
                "The workout {workout_id} is not scheduled on {}",
                params.date
            ))
        })?;
        if entry.activity.is_some() {
            return Err(invalid("That scheduled workout is done already".into()));
        }
        if existing.is_some() {
            return Err(invalid(format!(
                "The workout {workout_id} is already scheduled on {}",
                params.new_date
            )));
        }
        let workout = self.workout_name(workout_id).await?;

        let units = self.units();
        let detail = translate_and_replace(
            "confirm_reschedule",
            &[&bold(&workout), &bold(&date(day)), &bold(&date(new_day))],
            units.lang,
        );
        let Some(app) = self.confirm(detail).await else {
            return Ok(declined());
        };

        workouts::reschedule_planned_workout(
            &self.pool,
            &self.settings,
            &app.state::<ConnectHandle>(),
            &app.state::<MtpLock>(),
            day,
            workout_id,
            new_day,
        )
        .await
        .map_err(failed)?;
        self.changed(&app).await;
        json(&value!({ "rescheduled": true, "workout": workout, "date": date(new_day) }))
    }

    #[tool(
        description = "Enables or disables a workout, which sends it to the watch and Garmin \
                       Connect or takes it off them, and turns its load progression on or off. \
                       The user confirms it in the app first."
    )]
    async fn set_workout_status(
        &self,
        Parameters(params): Parameters<WorkoutStatusParams>,
    ) -> Result<CallToolResult, McpError> {
        let id = params.id;
        let workout = self
            .pool
            .run_in_connection(async move |conn| Ok(Workout::get(conn, id).await?))
            .await
            .map_err(internal)?
            .ok_or_else(|| invalid(format!("No workout with id {id}")))?;
        let enabled = params.enabled.filter(|&e| e != workout.enabled);
        let progression = params.progression.filter(|&p| p != workout.progression);
        if enabled.is_none() && progression.is_none() {
            return Err(invalid("Nothing changes".into()));
        }

        let units = self.units();
        let on_off = |on: bool| units.text(if on { "enabled" } else { "disabled" });
        let mut values = Vec::new();
        if let Some(enabled) = enabled {
            values.push(Change::new(
                units.text("enabled"),
                on_off(!enabled),
                on_off(enabled),
            ));
        }
        if let Some(progression) = progression {
            values.push(Change::new(
                units.text("progression"),
                on_off(!progression),
                on_off(progression),
            ));
        }
        let header = translate_and_replace(
            "confirm_workout_status",
            &[&bold(&workout.name)],
            units.lang,
        );
        let detail = detail(&units, header, &values);
        let Some(app) = self.confirm(detail).await else {
            return Ok(declined());
        };

        let (connect, mtp) = (app.state::<ConnectHandle>(), app.state::<MtpLock>());
        // The progression first, so a workout being enabled is sent with it
        if let Some(progression) = progression {
            workouts::set_workout_progression(
                &self.pool,
                &self.settings,
                &connect,
                &mtp,
                &app,
                id,
                progression,
            )
            .await
            .map_err(failed)?;
        }
        if let Some(enabled) = enabled {
            workouts::set_workout_status(&self.pool, &self.settings, &connect, &mtp, id, enabled)
                .await
                .map_err(failed)?;
        }
        self.changed(&app).await;
        json(&value!({ "updated": true, "name": workout.name }))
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

/// What saving `workout` changes: everything for a new one, else what differs from `before`, the
/// workout as stored, the sets of each exercise among it.
fn workout_detail(
    units: &Units,
    workout: &Workout,
    before: Option<&Workout>,
    zones: &HashMap<u16, String>,
) -> String {
    let zone = |workout: &Workout| {
        workout
            .zone
            .and_then(|id| zones.get(&id).cloned())
            .unwrap_or(NONE.to_string())
    };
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
        if workout.zone.is_some() {
            changes.push(Change::added(units.text("zone"), zone(workout)));
        }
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
    if workout.zone != before.zone {
        changes.push(Change::new(units.text("zone"), zone(before), zone(workout)));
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
