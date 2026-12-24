use std::collections::{BTreeSet, HashMap};

use crate::{
    dao::{
        activities::Activity,
        body::{composition::BodyComposition, measurement::BodyMeasurement},
        exercises::Exercise,
        sports::sub_sport::{STRENGTH_SPORT, STRENGTH_SUB_SPORT},
    },
    dto::{
        activities::ActivityDetails,
        body::{BodyCompositionItem, BodyMeasurementsItem},
        exercises::{ExerciseActivity, ExerciseDetails},
        report::{ReportData, ReportUser},
    },
    logic::activities::helpers::queries::fetch_activities_details,
    utils::weight::to_kg,
};

/// Strength activities with sets between `from` and `to` not hidden from the report (whether
/// counted for the stats or not), the sets of every exercise trained in them and the body
/// composition and measurements of the period.
pub(in crate::logic::report) async fn report_data(
    conn: &rusqlite_orm::rusqlite::Connection,
    from: u32,
    to: u32,
) -> rusqlite_orm::errors::Result<ReportData> {
    // Oldest first
    let timestamps: Vec<u32> = Activity::get_activities(
        conn,
        Some(from.into()),
        Some(to.into()),
        Some(STRENGTH_SPORT),
        Some(STRENGTH_SUB_SPORT),
    )
    .await?
    .iter()
    .rev()
    .filter(|s| !s.hide_report)
    .map(|s| s.date)
    .collect();
    let mut activity_details = fetch_activities_details(conn, &timestamps, false, false).await?;
    // Activities without any exercise set have nothing to report
    activity_details.retain(|d| d.steps.iter().any(|set| set.ex_cat.is_some()));

    // Newest first
    let all_body_composition = BodyComposition::get_by_range(conn, None).await?;
    let exercises = exercises_sets(conn, &activity_details, &all_body_composition).await?;

    let mut body_composition = all_body_composition
        .iter()
        .filter(|b| (from..=to).contains(&b.date))
        .map(BodyCompositionItem::from)
        .collect::<Vec<_>>();
    body_composition.reverse();

    let body_measurements = BodyMeasurement::get_by_range(conn, Some((from, to)))
        .await?
        .iter()
        .rev()
        .map(BodyMeasurementsItem::from)
        .collect();

    Ok(ReportData {
        activities: activity_details,
        exercises,
        body_composition,
        body_measurements,
        // Filled by the caller, from the settings
        user: ReportUser::default(),
    })
}

/// Every exercise trained in `activities` (oldest first), sorted by key and skipping the ones not
/// in the catalog, with its sets in each of them paired with the body weight of `body_composition`
/// (newest first) measured before it.
async fn exercises_sets(
    conn: &rusqlite_orm::rusqlite::Connection,
    activities: &[ActivityDetails],
    body_composition: &[BodyComposition],
) -> rusqlite_orm::errors::Result<Vec<ExerciseDetails>> {
    // Sorted and deduplicated; sets without exercise are skipped
    let trained: BTreeSet<(u16, u16)> = activities
        .iter()
        .flat_map(|d| &d.steps)
        .filter_map(|set| set.ex_cat.zip(set.ex_id))
        .collect();

    let mut catalog = Exercise::get_by_keys(conn, &trained).await?;
    Exercise::fill_muscles(conn, &mut catalog).await?;
    let mut by_key: HashMap<(u16, u16), ExerciseDetails> = catalog
        .iter()
        .map(|e| ((e.category, e.id), ExerciseDetails::from(e)))
        .collect();

    for activity in activities {
        let workout = format!("{}\n{}", activity.name, activity.timestamp);
        let weight = body_composition
            .iter()
            .find_map(|b| (b.date < activity.timestamp).then_some(to_kg(b.weight)));
        for set in &activity.steps {
            let Some(details) = set.ex_cat.zip(set.ex_id).and_then(|k| by_key.get_mut(&k)) else {
                continue;
            };
            if details.workouts.last() != Some(&workout) {
                details.workouts.push(workout.clone());
            }
            details
                .activities
                .entry(workout.clone())
                .or_insert_with(|| ExerciseActivity {
                    weight,
                    series: Vec::new(),
                })
                .series
                .push(set.clone());
        }
    }

    Ok(trained
        .iter()
        .filter_map(|key| by_key.remove(key))
        .collect())
}
