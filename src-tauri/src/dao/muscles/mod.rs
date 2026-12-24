pub mod exercise;

use rusqlite_orm::Entity;

#[tauri_rs_ts_ipc::model]
#[derive(Entity, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Muscle {
    name: String,
}
