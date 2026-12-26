//! The tools on the activities: their list, their sets and the sets by muscle, their corrections,
//! the creation of those done without a watch and their deletion.

use std::collections::BTreeSet;

use rmcp::{
    ErrorData as McpError, handler::server::wrapper::Parameters, model::CallToolResult, schemars,
    tool, tool_router,
};
use serde::Deserialize;
use serde_json::json as value;
use tauri::Manager;

use crate::{
    ConnectHandle, MtpLock,
    dao::{activities::Activity, exercises::Exercise, workouts::step::StepType},
    dto::activities::{
        ActivityDraft, ActivityStepDto, ActivityUpdate, NewActivity, NewActivitySet,
    },
    logic::activities::{
        self,
        helpers::{
            create::{activity_draft, invalid_reason, valid_set, workout_draft},
            queries::{fetch_activities, fetch_activity_details, muscle_sets},
        },
    },
    logic::workouts::helpers::queries::workout_details,
    mcp::{
        confirm::{Change, NONE, activity_set, bold, detail, new_activity_sets},
        output::{
            ActivityOut, ActivitySummaryOut, DraftOut, MuscleSetsOut, Units, average,
            average_percentages, date_time, heart_rate, minutes, parse_date, parse_date_time,
            sets_heart_rate_of,
        },
        server::{CoachServer, declined, failed, internal, invalid, json},
        tools::{DAY, RangeParams, parse_exercise_id, range},
    },
    utils::{
        time::now,
        translations::translate_and_replace,
        weight::{from_kg, to_kg},
    },
};

/// Days of activities listed when no range is given.
const DEFAULT_ACTIVITY_DAYS: u32 = 30;

/// Longest an activity may be created with, in minutes.
const MAX_ACTIVITY_MINUTES: u32 = 24 * 60;

#[derive(Deserialize, schemars::JsonSchema)]
pub(super) struct ActivityParams {
    /// The `id` of an activity, as `list_activities` gives it
    id: u32,
}

#[derive(Deserialize, schemars::JsonSchema)]
pub(super) struct SinceParams {
    /// First day, as YYYY-MM-DD. Defaults to 28 days ago
    since: Option<String>,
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
pub(super) struct DraftParams {
    /// The `id` of the workout to start from, as `list_workouts` gives it
    from_workout: Option<u16>,
    /// The `id` of the activity to start from, as `list_activities` gives it, instead of a workout
    from_activity: Option<u32>,
}

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct CreateActivityParams {
    /// The `id` of the workout that was done, as `list_workouts` gives it. Left out with
    /// `fromActivity`, the activity is created from scratch
    from_workout: Option<u16>,
    /// The `id` of the previous activity done again, as `list_activities` gives it, instead of a
    /// workout
    from_activity: Option<u32>,
    /// Name of the activity. Defaults to that of the workout or activity it starts from; required
    /// from scratch
    name: Option<String>,
    /// When it started, in local time, as YYYY-MM-DD HH:MM. Defaults to `minutes` ago, as if it had
    /// just finished
    start: Option<String>,
    /// How long it lasted, in minutes. Defaults to what the activity it starts from did, or the
    /// average of the workout; required from scratch and for a workout never done
    minutes: Option<u32>,
    /// Perceived effort of the session, 1-10
    rpe: Option<u8>,
    /// How the user felt: 0 very weak, 1 weak, 2 normal, 3 strong, 4 very strong
    feeling: Option<u8>,
    /// Notes of the activity
    notes: Option<String>,
    /// Every set and rest done, in order, one entry per set. Left out, those of the draft of the
    /// workout or activity, as they are; required from scratch
    sets: Option<Vec<NewSetParams>>,
}

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct NewSetParams {
    /// The `index` of a set of `get_activity_draft` to take: the other fields change it, and what
    /// is left out stays as it is. Left out, it is a new set
    draft_index: Option<usize>,
    /// One of exercise, warmup, recovery, cooldown, rest or other. A new set is an exercise by
    /// default
    kind: Option<String>,
    /// The exercise, as "category:id": required by an exercise set, optional for warmup, recovery,
    /// cooldown and other. Find ids with `search_exercises`
    exercise_id: Option<String>,
    /// Reps done
    reps: Option<u16>,
    /// Time in seconds, for a rest or instead of reps
    seconds: Option<u32>,
    /// Load lifted, in the weight unit of the profile
    weight: Option<f32>,
}

/// What an activity is created from.
struct Source {
    draft: ActivityDraft,
    /// What it lasted, `None` if it isn't known
    minutes: Option<u32>,
}

impl CoachServer {
    /// The workout or activity to create an activity from, `None` with neither.
    async fn activity_source(
        &self,
        workout: Option<u16>,
        activity: Option<u32>,
    ) -> Result<Option<Source>, McpError> {
        let (source, missing) = match (workout, activity) {
            (None, None) => return Ok(None),
            (Some(_), Some(_)) => {
                return Err(invalid(
                    "Give either `fromWorkout` or `fromActivity`, not both".into(),
                ));
            }
            (Some(id), None) => (
                self.pool
                    .run_in_connection(async move |conn| {
                        let Some(draft) = workout_draft(conn, id).await? else {
                            return Ok(None);
                        };
                        let seconds = workout_details(conn, id).await?.avg_time;
                        Ok(Some((draft, seconds)))
                    })
                    .await,
                format!("No workout with id {id}"),
            ),
            (None, Some(id)) => (
                self.pool
                    .run_in_connection(async move |conn| {
                        let Some(draft) = activity_draft(conn, id).await? else {
                            return Ok(None);
                        };
                        let details = fetch_activities_details_checked(conn, id).await?;
                        Ok(Some((draft, details.map_or(0, |d| d.timer_time))))
                    })
                    .await,
                format!("No activity with id {id}"),
            ),
        };
        let (draft, seconds) = source.map_err(internal)?.ok_or_else(|| invalid(missing))?;
        if draft.sets.is_empty() {
            return Err(invalid("It has no strength sets to start from".into()));
        }
        Ok(Some(Source {
            draft,
            minutes: (seconds > 0).then(|| minutes(seconds).max(1)),
        }))
    }
}

#[tool_router(router = activities_router, vis = "pub(crate)")]
impl CoachServer {
    #[tool(
        annotations(read_only_hint = true),
        description = "Activities in a range of days, newest first: date, name, sport, duration, \
                       calories, training load, Body Battery at the start and end with its change, \
                       whether they have strength sets and records, and the average intensity and \
                       performance of the sets. avgPerformancePct averages the best set of each \
                       exercise: the 1RM it estimates as a percentage of the best one in the 8 \
                       weeks up to the activity, itself included. 100 is matching that best, so \
                       a value low for the user tells a bad day. Without `bodyBattery`, what \
                       it took is unknown, not zero: the watch didn't record it, or it was at its \
                       minimum of 5 all along. The user left those with `hiddenFromStats` out of \
                       their stats (a test, a mistaken import…): don't judge their progression or \
                       strength volume by them."
    )]
    async fn list_activities(
        &self,
        Parameters(params): Parameters<RangeParams>,
    ) -> Result<CallToolResult, McpError> {
        let (from, to) = range(&params.from, &params.to, DEFAULT_ACTIVITY_DAYS)?;
        let activities = self
            .pool
            .run_in_connection(async move |conn| {
                Ok(fetch_activities(conn, Some(from as i32), Some(to as i32), None, None).await?)
            })
            .await
            .map_err(internal)?;
        let units = self.units();
        json(
            &activities
                .iter()
                .map(|a| ActivitySummaryOut {
                    id: a.timestamp,
                    date: date_time(a.timestamp),
                    name: a.name.clone(),
                    sport: units.text(&format!("sport_{}", a.sport)),
                    minutes: minutes(a.timer_time),
                    calories: Some(a.active_calories).filter(|kcal| *kcal > 0),
                    training_load: Some(a.training_load).filter(|load| *load > 0.0),
                    body_battery: a.body_battery.map(Into::into),
                    hidden_from_stats: a.hide_stats,
                    has_sets: a.has_sets,
                    has_record: a.has_record,
                    avg_intensity_pct: average(a.intensity_sum, a.intensity_sets),
                    avg_performance_pct: average(a.performance_sum, a.performance_exercises),
                })
                .collect::<Vec<_>>(),
        )
    }

    #[tool(
        annotations(read_only_hint = true),
        description = "One activity with every set and step in order (exercise, reps, load, what \
                       the workout planned, rest seconds, intensity, \
                       performance, records), its average intensity and performance as in \
                       `list_activities`, its perceived \
                       effort, feeling, notes, whether the user hid it from the stats or from the \
                       report, muscles worked, Body Battery at the start and end \
                       with its change (missing if unknown, not zero), and its heart rate with the \
                       time in each zone. Each set and rest has its heart rate (average, max, min, at \
                       its start and at its end) when the times of the samples were recorded."
    )]
    async fn get_activity(
        &self,
        Parameters(params): Parameters<ActivityParams>,
    ) -> Result<CallToolResult, McpError> {
        let id = params.id;
        let details = self
            .pool
            .run_in_connection(async move |conn| {
                Ok(fetch_activities_details_checked(conn, id).await?)
            })
            .await
            .map_err(internal)?
            .ok_or_else(|| McpError::invalid_params(format!("No activity with id {id}"), None))?;
        let units = self.units();
        let heart_rate = heart_rate(&details);
        let sets_heart_rate = sets_heart_rate_of(&details);
        let (avg_intensity_pct, avg_performance_pct) = average_percentages(&details.steps);
        json(&ActivityOut {
            id: details.timestamp,
            date: date_time(details.timestamp),
            name: details.name,
            sport: units.text(&format!("sport_{}", details.sport)),
            minutes: minutes(details.timer_time),
            active_minutes: minutes(details.active_time),
            calories: Some(details.active_calories).filter(|kcal| *kcal > 0),
            training_load: Some(details.training_load).filter(|load| *load > 0.0),
            aerobic_effect: details.aerobic_effect,
            anaerobic_effect: details.anaerobic_effect,
            avg_intensity_pct,
            avg_performance_pct,
            body_battery: details
                .body_battery_start
                .zip(details.body_battery_end)
                .map(Into::into),
            hidden_from_stats: details.hide_stats,
            hidden_from_report: details.hide_report,
            rpe: details.rpe,
            feeling: details.feeling.map(|f| units.text(&format!("feeling_{f}"))),
            notes: details.notes,
            primary_muscles: units.muscles(&details.primary_muscles),
            secondary_muscles: units.muscles(&details.secondary_muscles),
            heart_rate,
            sets: units.sets(&details.steps, &sets_heart_rate),
        })
    }

    #[tool(
        annotations(read_only_hint = true),
        description = "Strength sets done since a day, added up by muscle: as primary and as \
                       secondary muscle of the exercise, in how many weeks of the period it was \
                       worked, and by which exercises. Useful to check weekly volume per muscle."
    )]
    async fn get_muscle_sets(
        &self,
        Parameters(params): Parameters<SinceParams>,
    ) -> Result<CallToolResult, McpError> {
        let since = match &params.since {
            Some(day) => parse_date(day).map_err(invalid)?,
            None => now().saturating_sub(28 * DAY),
        };
        let sets = muscle_sets(&self.pool, since).await.map_err(internal)?;
        let units = self.units();
        json(
            &sets
                .iter()
                .map(|(muscle, s)| MuscleSetsOut {
                    muscle: units.muscle(muscle),
                    primary_sets: s.primary,
                    secondary_sets: s.secondary,
                    weeks_worked: s.weeks,
                    exercises: s
                        .exercises
                        .iter()
                        .map(|e| units.exercise(e.ex_cat, e.ex_id))
                        .collect(),
                })
                .collect::<Vec<_>>(),
        )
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
        annotations(destructive_hint = true),
        description = "Deletes an activity with its sets, for good, from Garmin Connect too when \
                       the user is signed in. The records, the loads as a percentage of the 1RM \
                       and the progression suggestions are computed again without it. The user \
                       confirms it in the app first."
    )]
    async fn delete_activity(
        &self,
        Parameters(params): Parameters<ActivityParams>,
    ) -> Result<CallToolResult, McpError> {
        let id = params.id;
        let name = self
            .pool
            .run_in_connection(async move |conn| {
                Ok(fetch_activities_details_checked(conn, id).await?)
            })
            .await
            .map_err(internal)?
            .ok_or_else(|| invalid(format!("No activity with id {id}")))?
            .name;

        let key = if self.app.state::<ConnectHandle>().logged_user().is_some() {
            "confirm_activity_delete_connect"
        } else {
            "confirm_activity_delete"
        };
        let detail = translate_and_replace(
            key,
            &[&bold(&name), &bold(&date_time(id))],
            self.units().lang,
        );
        let Some(app) = self.confirm_deletion(detail).await else {
            return Ok(declined());
        };

        activities::delete_activity(
            &self.pool,
            &self.settings,
            &app.state::<ConnectHandle>(),
            &app.state::<MtpLock>(),
            &app,
            id,
        )
        .await
        .map_err(failed)?;
        self.changed(&app).await;
        json(&value!({ "deleted": true, "activity": name }))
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
        annotations(read_only_hint = true),
        description = "What `create_activity` starts from for a workout, its sets as if done as \
                       planned with the repeats unrolled, or for a previous activity, its sets as \
                       they were done: name, minutes and every set and rest with its `index`. Read \
                       it before creating an activity whose sets differ from them."
    )]
    async fn get_activity_draft(
        &self,
        Parameters(params): Parameters<DraftParams>,
    ) -> Result<CallToolResult, McpError> {
        let Source { draft, minutes } = self
            .activity_source(params.from_workout, params.from_activity)
            .await?
            .ok_or_else(|| invalid("Give `fromWorkout` or `fromActivity`".into()))?;
        let units = self.units();
        json(&DraftOut {
            name: draft.name,
            workout_id: draft.workout,
            minutes,
            now: date_time(now()),
            sets: draft
                .sets
                .iter()
                .enumerate()
                .map(|(index, set)| units.draft_set(index, set))
                .collect(),
        })
    }

    #[tool(
        description = "Registers a strength activity done without a watch: from a workout, from a \
                       previous activity, or from scratch. Without `sets` it is done exactly as \
                       the workout planned or as that activity; with them, they are all its sets, \
                       those of the draft taken by `draftIndex`. It counts for records, 1RM and \
                       progression, fulfills the plan of its workout for that day, and stays in \
                       the app, not in Garmin Connect. Don't use it for a session recorded with \
                       the watch: import it instead. Don't make up what the user didn't tell: \
                       ask. The user confirms it in the app first."
    )]
    async fn create_activity(
        &self,
        Parameters(params): Parameters<CreateActivityParams>,
    ) -> Result<CallToolResult, McpError> {
        if let Some(rpe) = params.rpe.filter(|rpe| !(1..=10).contains(rpe)) {
            return Err(invalid(format!("RPE {rpe} out of 1-10")));
        }
        if let Some(feeling) = params.feeling.filter(|feeling| *feeling > 4) {
            return Err(invalid(format!("Feeling {feeling} out of 0-4")));
        }
        let source = self
            .activity_source(params.from_workout, params.from_activity)
            .await?;
        let (draft, source_minutes) = match source {
            Some(source) => (Some(source.draft), source.minutes),
            None => (None, None),
        };

        let name = params
            .name
            .or_else(|| draft.as_ref().map(|d| d.name.clone()))
            .map(|name| name.trim().to_string())
            .filter(|name| !name.is_empty())
            .ok_or_else(|| invalid("The activity needs a name".into()))?;
        let minutes = params
            .minutes
            .or(source_minutes)
            .ok_or_else(|| invalid("The activity needs `minutes`: ask the user".into()))?;
        if !(1..=MAX_ACTIVITY_MINUTES).contains(&minutes) {
            return Err(invalid(format!("minutes must be 1-{MAX_ACTIVITY_MINUTES}")));
        }
        let duration = minutes * 60;
        let timestamp = match &params.start {
            Some(start) => parse_date_time(start).map_err(invalid)?,
            // To the minute, as those typed
            None => (now() - duration) / 60 * 60,
        };
        if timestamp > now() {
            return Err(invalid(format!(
                "The activity can't start in the future: it is {}",
                date_time(now())
            )));
        }

        let units = self.units();
        let workout = draft.as_ref().and_then(|d| d.workout);
        let sets = build_new_sets(
            &units,
            draft.map(|d| d.sets).unwrap_or_default(),
            params.sets.as_deref(),
        )?;
        let activity = NewActivity {
            name: name.clone(),
            workout,
            timestamp,
            duration,
            rpe: params.rpe,
            feeling: params.feeling,
            notes: params
                .notes
                .map(|n| n.trim().to_string())
                .filter(|n| !n.is_empty()),
            sets,
        };
        if invalid_reason(&activity, now().into()).is_some() {
            return Err(invalid(
                "The activity needs from 1 to 255 sets, rests included, and some exercise".into(),
            ));
        }

        let exercises: BTreeSet<(u16, u16)> = activity
            .sets
            .iter()
            .filter_map(|s| s.ex_cat.zip(s.ex_id))
            .collect();
        let (exists, missing) = self
            .pool
            .run_in_connection(async move |conn| {
                let exists = !Activity::get_existing_dates(conn, &[timestamp])
                    .await?
                    .is_empty();
                let mut missing = Vec::new();
                for &(category, id) in &exercises {
                    if Exercise::get(conn, category, id).await?.is_none() {
                        missing.push(format!("{category}:{id}"));
                    }
                }
                Ok((exists, missing))
            })
            .await
            .map_err(internal)?;
        if exists {
            return Err(invalid(format!(
                "There is already an activity that starts at {}",
                date_time(timestamp)
            )));
        }
        if !missing.is_empty() {
            return Err(invalid(format!(
                "Unknown exercises: {}. Find them with `search_exercises`",
                missing.join(", ")
            )));
        }

        let mut changes = Vec::new();
        if let Some(workout) = workout {
            changes.push(Change::added(
                units.text("workout"),
                self.workout_name(workout).await?,
            ));
        }
        changes.push(Change::added(
            units.text("duration_minutes"),
            minutes.to_string(),
        ));
        changes.extend(
            new_activity_sets(&units, &activity.sets)
                .into_iter()
                .map(|(exercise, sets)| Change::added(exercise, sets)),
        );
        if let Some(rpe) = activity.rpe {
            changes.push(Change::added(units.text("rpe"), rpe.to_string()));
        }
        if let Some(feeling) = activity.feeling {
            changes.push(Change::added(
                units.text("feeling"),
                units.text(&format!("feeling_{feeling}")),
            ));
        }
        if let Some(notes) = &activity.notes {
            changes.push(Change::added(units.text("notes"), notes.clone()));
        }
        let header = translate_and_replace(
            "confirm_activity_create",
            &[&bold(&name), &bold(&date_time(timestamp))],
            units.lang,
        );
        let detail = detail(&units, header, &changes);
        let Some(app) = self.confirm(detail).await else {
            return Ok(declined());
        };

        activities::create_activity(
            &self.pool,
            &self.settings,
            &app.state::<ConnectHandle>(),
            &app.state::<MtpLock>(),
            &app,
            activity,
        )
        .await
        .map_err(failed)?;
        self.changed(&app).await;
        json(&value!({
            "created": true,
            "id": timestamp,
            "name": name,
            "start": date_time(timestamp),
        }))
    }
}

/// The sets of an activity to create: those of `params`, which may take the ones of `draft`, or the
/// whole of `draft` without them.
pub(crate) fn build_new_sets(
    units: &Units,
    draft: Vec<NewActivitySet>,
    params: Option<&[NewSetParams]>,
) -> Result<Vec<NewActivitySet>, McpError> {
    let sets = match params {
        None => draft,
        Some(params) => params
            .iter()
            .enumerate()
            .map(|(idx, p)| {
                new_set(units, &draft, p).map_err(|e| invalid(format!("Set {idx}: {e}")))
            })
            .collect::<Result<_, _>>()?,
    };
    // The watch may have left sets of the draft without exercise
    if let Some(idx) = sets.iter().position(|set| !valid_set(set)) {
        return Err(invalid(format!(
            "Set {idx}: an exercise needs `exerciseId` and `reps` or `seconds`; a rest, only \
             `seconds`"
        )));
    }
    Ok(sets)
}

/// The set `params` describes, on top of the one of `draft` it takes, if any.
fn new_set(
    units: &Units,
    draft: &[NewActivitySet],
    params: &NewSetParams,
) -> Result<NewActivitySet, String> {
    let mut set = match params.draft_index {
        Some(index) => draft
            .get(index)
            .cloned()
            .ok_or_else(|| format!("no set {index} in the draft"))?,
        None => NewActivitySet {
            ex_cat: None,
            ex_id: None,
            kind: StepType::Exercise,
            reps: 0,
            reps_ref: None,
            weight: 0.0,
            weight_ref: None,
            duration: None,
            duration_ref: None,
        },
    };
    if let Some(kind) = &params.kind {
        set.kind = match kind.trim().to_lowercase().as_str() {
            "exercise" => StepType::Exercise,
            "warmup" => StepType::Warmup,
            "recovery" => StepType::Recovery,
            "cooldown" => StepType::Cooldown,
            "rest" => StepType::Rest,
            "other" => StepType::Other,
            other => return Err(format!("unknown kind '{other}'")),
        };
    }
    if set.kind == StepType::Rest && (params.reps.is_some() || params.weight.is_some()) {
        return Err("a rest only has `seconds`".into());
    }
    if let Some(exercise) = &params.exercise_id {
        let (category, id) = parse_exercise_id(exercise).map_err(|e| e.message.to_string())?;
        if (set.ex_cat, set.ex_id) != (Some(category), Some(id)) {
            (set.ex_cat, set.ex_id) = (Some(category), Some(id));
            // The targets were for the other exercise
            (set.reps_ref, set.weight_ref, set.duration_ref) = (None, None, None);
        }
    }
    match (params.reps, params.seconds) {
        (Some(_), Some(_)) => return Err("give `reps` or `seconds`, not both".into()),
        (Some(0), _) | (_, Some(0)) => {
            return Err("`reps` and `seconds` must be at least 1".into());
        }
        (Some(reps), None) => {
            set.reps = reps;
            (set.duration, set.duration_ref) = (None, None);
        }
        (None, Some(seconds)) => {
            set.duration = Some(seconds);
            (set.reps, set.reps_ref) = (0, None);
        }
        (None, None) => {}
    }
    match params.weight {
        Some(weight) if weight < 0.0 => return Err("weight can't be negative".into()),
        Some(weight) => set.weight = units.kg(weight),
        None => {}
    }
    Ok(set)
}

/// The activity `id`, `None` if there is none.
pub(super) async fn fetch_activities_details_checked(
    conn: &rusqlite_orm::rusqlite::Connection,
    id: u32,
) -> rusqlite_orm::errors::Result<Option<crate::dto::activities::ActivityDetails>> {
    // The query panics on a missing activity, so it is looked up first
    if Activity::get_name(conn, id).await?.is_none() {
        return Ok(None);
    }
    Ok(Some(fetch_activity_details(conn, id, false, false).await?))
}
