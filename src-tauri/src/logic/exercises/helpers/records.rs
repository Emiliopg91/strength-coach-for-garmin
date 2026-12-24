use crate::dao::activities::step::ActivityStep;

/// Recomputes the personal records, current and past, and the intensity and performance of the sets
/// of every exercise with some recorded set. Run by the migration that added `was_pr`, `intensity`
/// and `performance`, so it must only use columns that existed by then.
pub(crate) async fn update_all_records(
    tx: &rusqlite_orm::rusqlite::Transaction<'_>,
) -> rusqlite_orm::errors::Result<()> {
    let exercises = ActivityStep::get_performed_exercises(tx).await?;
    ActivityStep::update_prs(tx, &exercises, &[]).await?;
    ActivityStep::update_intensities(tx, &exercises).await?;
    ActivityStep::update_performances(tx, &exercises).await
}
