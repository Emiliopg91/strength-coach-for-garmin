//! The tools Claude can call to read the database of the profile. Those that change it are in
//! [`super::write`].

use std::{collections::HashMap, time::Instant};

use rmcp::{
    ErrorData as McpError, RoleServer, ServerHandler,
    handler::server::{router::tool::ToolRouter, tool::ToolCallContext, wrapper::Parameters},
    model::{
        CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, Implementation,
        ServerCapabilities, ServerConfig,
    },
    schemars,
    service::RequestContext,
    tool, tool_handler, tool_router,
};
use rusqlite_orm::database::DatabasePool;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

use crate::{
    SettingsLock,
    dao::{
        activity::Activity, body_metric::BodyMetric, exercise::Exercise,
        exercise_equipment::ExerciseEquipment, user::User, workout::Workout,
    },
    logic::{
        activities::helpers::queries::{fetch_activities, fetch_activity_details, muscle_sets},
        equipment,
        exercises::helpers::{
            progressions::progression_suggestions,
            queries::{exercise_list, exercises_catalog, fetch_exercise_details},
        },
        workouts::helpers::queries::{planned_workouts, workout_details, workout_list},
    },
    mcp::audit,
    mcp::output::{
        ActivityOut, ActivitySummaryOut, BodyMetricOut, CatalogExerciseOut, ExerciseHistoryOut,
        ExerciseSessionOut, ExerciseSummaryOut, MuscleSetsOut, PlanOut, ProfileOut, ProgressionOut,
        RecordOut, Units, WorkoutOut, WorkoutSessionOut, WorkoutStepOut, WorkoutSummaryOut, date,
        date_time, minutes, parse_date, step_kind,
    },
    utils::{
        constants,
        time::now,
        translations::{Languages, translate},
        weight::to_kg,
    },
};

const INSTRUCTIONS: &str = "Strength training data of one profile of Strength Coach for Garmin: \
    the activities imported from Garmin watches with their sets, the exercises with their history \
    and personal records, the load progression suggestions, the workouts and their schedule, \
    the body metrics and the gym equipment, and tools to change them: the user confirms each change in the app before it \
    is made. Loads are in the weight unit `get_profile` gives, dates in local \
    time. Exercise ids look like \"4:21\"; get them from `list_exercises`, \
    `search_exercises` or the activities.";

/// Days of activities listed when no range is given.
const DEFAULT_ACTIVITY_DAYS: u32 = 30;
const DAY: u32 = 24 * 60 * 60;

#[derive(Clone)]
pub(crate) struct CoachServer {
    pub(super) pool: DatabasePool,
    /// The settings of the app, which give the language and units of the answers
    pub(super) settings: SettingsLock,
    /// The app, which asks the user to confirm the changes and tells its views to reload
    pub(super) app: AppHandle,
    tool_router: ToolRouter<Self>,
}

#[derive(Deserialize, schemars::JsonSchema)]
pub(super) struct RangeParams {
    /// First day, as YYYY-MM-DD. Defaults to 30 days ago
    from: Option<String>,
    /// Last day, as YYYY-MM-DD, included. Defaults to today
    to: Option<String>,
}

#[derive(Deserialize, schemars::JsonSchema)]
pub(super) struct ActivityParams {
    /// The `id` of an activity, as `list_activities` gives it
    id: u32,
}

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
pub(super) struct SinceParams {
    /// First day, as YYYY-MM-DD. Defaults to 28 days ago
    since: Option<String>,
}

#[derive(Deserialize, schemars::JsonSchema)]
pub(super) struct WorkoutParams {
    /// The `id` of a workout, as `list_workouts` gives it
    id: u16,
    /// How many of the latest sessions to return. Defaults to 10
    sessions: Option<usize>,
}

impl CoachServer {
    /// The server of the tools on the data of `app`, which must manage its states already.
    pub(crate) fn new(app: AppHandle) -> Self {
        Self {
            pool: app.state::<DatabasePool>().inner().clone(),
            settings: app.state::<SettingsLock>().inner().clone(),
            app,
            tool_router: Self::read_router() + Self::write_router() + Self::memory_router(),
        }
    }

    pub(super) fn units(&self) -> Units {
        Units::new(&self.settings.read().unwrap())
    }
}

#[tool_router(router = read_router, vis = "pub(crate)")]
impl CoachServer {
    #[tool(
        description = "The user of the profile (gender, birth date, height, daily activity, weight \
                       goal) and the weight unit of every load."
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
            daily_activity: user.daily_activity.to_string(),
            weight_goal: user.weight_goal.to_string(),
        })
    }

    #[tool(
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
                    calories: a.active_calories,
                    training_load: a.training_load,
                    has_sets: a.has_sets,
                    has_record: a.has_record,
                    avg_intensity_pct: (a.intensity_sets > 0)
                        .then(|| a.intensity_sum / a.intensity_sets),
                })
                .collect::<Vec<_>>(),
        )
    }

    #[tool(
        description = "One activity with every set and step in order (exercise, reps, load, what \
                       the workout planned, rest seconds, intensity, records), its perceived \
                       effort, feeling, notes and muscles worked."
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
        json(&ActivityOut {
            id: details.timestamp,
            date: date_time(details.timestamp),
            name: details.name,
            sport: units.text(&format!("sport_{}", details.sport)),
            minutes: minutes(details.timer_time),
            active_minutes: minutes(details.active_time),
            calories: details.active_calories,
            training_load: details.training_load,
            aerobic_effect: details.aerobic_effect,
            anaerobic_effect: details.anaerobic_effect,
            rpe: details.rpe,
            feeling: details.feeling.map(|f| units.text(&format!("feeling_{f}"))),
            notes: details.notes,
            primary_muscles: units.muscles(&details.primary_muscles),
            secondary_muscles: units.muscles(&details.secondary_muscles),
            sets: details.steps.iter().map(|s| units.set(s)).collect(),
        })
    }

    #[tool(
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
                        equipped: e.equipped,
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
        description = "History of one exercise: its sets in each of the latest sessions, its \
                       personal record, its progression settings (reps range and load increment), \
                       muscles, notes and how it is loaded (ids of the equipment of `get_equipment`)."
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
                    ExerciseEquipment::get(conn, category, id).await?,
                )))
            })
            .await
            .map_err(internal)?
            .ok_or_else(|| {
                McpError::invalid_params(format!("No exercise with id {}", params.id), None)
            })?;
        let (details, loading) = details;
        let units = self.units();

        // Keyed by "<workout>\n<activity>"
        let mut sessions: Vec<ExerciseSessionOut> = details
            .activities
            .iter()
            .filter_map(|(key, activity)| {
                let (workout, activity_id) = key.rsplit_once('\n')?;
                let activity_id: u32 = activity_id.parse().ok()?;
                Some(ExerciseSessionOut {
                    date: date_time(activity_id),
                    activity_id,
                    workout: workout.to_string(),
                    body_weight: activity.weight.map(|w| units.weight(w)),
                    sets: activity.series.iter().map(|s| units.set(s)).collect(),
                })
            })
            .collect();
        sessions.sort_by_key(|s| std::cmp::Reverse(s.activity_id));
        sessions.truncate(params.sessions.unwrap_or(10));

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
            primary_muscles: units.muscles(&details.primary_muscles),
            secondary_muscles: units.muscles(&details.secondary_muscles),
            notes: details.notes,
            loading: loading.map(|l| units.loading(&l.into())),
            sessions,
        })
    }

    #[tool(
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
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for CoachServer {
    /// Calls the tool through the router, as the macro would, logging the call for the audit.
    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, McpError> {
        let tool = request.name.to_string();
        let arguments = request
            .arguments
            .as_ref()
            .and_then(|a| serde_json::to_string(a).ok())
            .unwrap_or_default();
        let call = audit::next_call();
        audit::tool_started(call, &tool, &arguments);
        let started = Instant::now();
        let result = self
            .tool_router
            .call(ToolCallContext::new(self, request, context))
            .await;
        audit::tool_finished(call, &tool, &result, started.elapsed());
        result
    }

    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new(
                constants::APP_NAME.to_string(),
                constants::APP_VERSION.to_string(),
            ))
            .with_instructions(INSTRUCTIONS)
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

/// The bounds of the days `from` to `to`, both included, the last `default_days` by default.
fn range(
    from: &Option<String>,
    to: &Option<String>,
    default_days: u32,
) -> Result<(u32, u32), McpError> {
    let to = match to {
        Some(day) => parse_date(day).map_err(invalid)? + DAY - 1,
        None => now(),
    };
    let from = match from {
        Some(day) => parse_date(day).map_err(invalid)?,
        None => to.saturating_sub(default_days * DAY),
    };
    Ok((from, to))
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

pub(super) fn parse_exercise_id(id: &str) -> Result<(u16, u16), McpError> {
    id.split_once(':')
        .and_then(|(c, i)| Some((c.trim().parse().ok()?, i.trim().parse().ok()?)))
        .ok_or_else(|| {
            McpError::invalid_params(
                format!("Invalid exercise id '{id}', expected \"4:21\""),
                None,
            )
        })
}

pub(super) fn json<T: Serialize>(value: &T) -> Result<CallToolResult, McpError> {
    Ok(CallToolResult::success(vec![ContentBlock::json(value)?]))
}

pub(super) fn internal(e: impl std::fmt::Display) -> McpError {
    McpError::internal_error(e.to_string(), None)
}

pub(super) fn invalid(e: String) -> McpError {
    McpError::invalid_params(e, None)
}
