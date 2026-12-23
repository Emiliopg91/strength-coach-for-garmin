//! The tools on the activities: their list, their sets and the sets by muscle, and their
//! corrections.

use rmcp::{
    ErrorData as McpError, handler::server::wrapper::Parameters, model::CallToolResult, schemars,
    tool, tool_router,
};
use serde::Deserialize;
use serde_json::json as value;
use tauri::Manager;

use crate::{
    ConnectHandle, MtpLock,
    dao::{activity::Activity, exercise::Exercise, workout_step::StepType},
    dto::activities::{ActivityStepDto, ActivityUpdate},
    logic::activities::{
        self,
        helpers::queries::{fetch_activities, fetch_activity_details, muscle_sets},
    },
    mcp::{
        confirm::{Change, NONE, activity_set, bold, detail},
        output::{
            ActivityOut, ActivitySummaryOut, MuscleSetsOut, date_time, heart_rate, minutes,
            parse_date, sets_heart_rate_of,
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

#[tool_router(router = activities_router, vis = "pub(crate)")]
impl CoachServer {
    #[tool(
        annotations(read_only_hint = true),
        description = "Activities in a range of days, newest first: date, name, sport, duration, \
                       calories, training load and whether they have strength sets and records."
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
                    has_sets: a.has_sets,
                    has_record: a.has_record,
                    avg_intensity_pct: (a.intensity_sets > 0)
                        .then(|| a.intensity_sum / a.intensity_sets),
                })
                .collect::<Vec<_>>(),
        )
    }

    #[tool(
        annotations(read_only_hint = true),
        description = "One activity with every set and step in order (exercise, reps, load, what \
                       the workout planned, rest seconds, intensity, records), its perceived \
                       effort, feeling, notes, muscles worked, and its heart rate with the time \
                       in each zone. Each set and rest has its heart rate (average, max, min, at \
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
