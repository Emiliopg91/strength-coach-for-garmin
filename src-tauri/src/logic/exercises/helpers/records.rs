use crate::dao::activity_step::ActivityStep;

/// Recomputes the personal records, current and past, of every exercise with some recorded set. Run
/// by the migration that added `was_pr`, so it must only use columns that existed by then.
pub(crate) async fn update_all_prs(
    tx: &rusqlite_orm::rusqlite::Transaction<'_>,
) -> rusqlite_orm::errors::Result<()> {
    let exercises = ActivityStep::get_performed_exercises(tx).await?;
    ActivityStep::update_prs(tx, &exercises, &[])
        .await
        .map(|_| ())
}
