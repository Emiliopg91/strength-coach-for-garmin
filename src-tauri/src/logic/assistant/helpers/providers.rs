//! What the user chose for each AI provider: its model and effort, and which one is in use.

use rusqlite_orm::database::DatabasePool;

use crate::{
    ai::{
        registry,
        types::{Effort, ProviderId},
    },
    dao::assistant::Assistant,
};

/// What is chosen for every provider, with the defaults of those never set.
pub(crate) async fn providers(pool: &DatabasePool) -> Result<Vec<Assistant>, String> {
    pool.run_in_connection(async |conn| {
        let mut providers = Vec::new();
        for id in ProviderId::ALL {
            providers.push(Assistant::get(conn, id).await?);
        }
        Ok(providers)
    })
    .await
    .map_err(|e| e.to_string())
}

/// The provider in use, `None` if the assistant is off.
pub(crate) async fn active(pool: &DatabasePool) -> Result<Option<Assistant>, String> {
    pool.run_in_connection(async |conn| Ok(Assistant::get_active(conn).await?))
        .await
        .map_err(|e| e.to_string())
}

/// The model to use of `provider`: the chosen one, or its default one.
pub(crate) async fn model(pool: &DatabasePool, provider: ProviderId) -> Result<String, String> {
    let chosen = pool
        .run_in_connection(async move |conn| Ok(Assistant::get(conn, provider).await?))
        .await
        .map_err(|e| e.to_string())?;
    let offered = registry::models(provider).await;
    Ok(registry::model_or_default(
        &offered,
        chosen.model.as_deref(),
    ))
}

/// Puts `provider` in use in place of the one that was, none if `None`.
pub(crate) async fn select(
    pool: &DatabasePool,
    provider: Option<ProviderId>,
) -> Result<(), String> {
    pool.run_in_transaction(async move |tx| {
        Assistant::deactivate_all(tx).await?;
        if let Some(id) = provider {
            let mut chosen = Assistant::get(tx, id).await?;
            chosen.active = true;
            chosen.save(tx).await?;
        }
        Ok(())
    })
    .await
    .map_err(|e| e.to_string())
}

/// Stores the `model` and `effort` of `provider`.
pub(crate) async fn update(
    pool: &DatabasePool,
    provider: ProviderId,
    model: String,
    effort: Effort,
) -> Result<(), String> {
    pool.run_in_transaction(async move |tx| {
        let mut chosen = Assistant::get(tx, provider).await?;
        chosen.model = Some(model);
        chosen.effort = effort;
        chosen.save(tx).await?;
        Ok(())
    })
    .await
    .map_err(|e| e.to_string())
}
