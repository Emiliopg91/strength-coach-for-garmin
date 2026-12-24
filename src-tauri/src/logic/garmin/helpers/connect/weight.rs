use std::collections::BTreeSet;

use rusqlite_orm::database::DatabasePool;
use tauri_plugin_log::log::info;

use crate::{
    ConnectHandle, SettingsLock,
    dao::body::composition::BodyComposition,
    dto::notifications::{NotificationDefinition, NotificationKind},
    logic::{report_error, settings_language},
    utils::notifications::show_notification,
    utils::translations::{translate, translate_and_replace},
};

/// Weight entries fetched from Connect, with the dates of the entries already stored.
pub(in crate::logic::garmin) type FetchedWeight = (Vec<BodyComposition>, BTreeSet<u32>);

/// Downloads the Connect weight entries logged since the newest stored entry.
pub(in crate::logic::garmin) async fn fetch_weight(
    pool: &DatabasePool,
    connect: &ConnectHandle,
) -> Result<FetchedWeight, String> {
    let existing = pool
        .run_in_connection(async |conn| Ok(BodyComposition::get_dates(conn).await?))
        .await
        .map_err(|e| e.to_string())?;

    let entries = connect
        .list_weight(existing.last().copied())
        .await
        .map_err(|e| e.to_string())?;

    Ok((entries, existing))
}

/// Stores the new entries of `fetched` and notifies how it went. Returns how many were added.
pub(in crate::logic::garmin) async fn store_weight(
    pool: &DatabasePool,
    settings: &SettingsLock,
    fetched: Result<FetchedWeight, String>,
) -> Result<usize, String> {
    let res: Result<usize, String> = async {
        let (mut entries, existing) = fetched?;
        if entries.is_empty() {
            return Ok(0);
        }
        pool.run_in_transaction(async move |tx| {
            Ok(BodyComposition::insert_new(tx, &mut entries, &existing).await?)
        })
        .await
        .map_err(|e| e.to_string())
    }
    .await;

    match res {
        Ok(0) => {
            info!("No body composition added");
            Ok(0)
        }
        Ok(added) => {
            info!("{} entries of body composition added succesfully", added);
            let lang = settings_language(settings);
            show_notification(NotificationDefinition {
                title: translate("ok_import_body_composition", lang),
                body: translate_and_replace(
                    "imported_n_body_composition",
                    &[&added.to_string()],
                    lang,
                ),
                kind: NotificationKind::Temporal,
            });
            Ok(added)
        }
        Err(e) => Err(report_error(
            e,
            settings,
            "error_adding_body_composition",
            "Error adding the body composition",
        )),
    }
}
