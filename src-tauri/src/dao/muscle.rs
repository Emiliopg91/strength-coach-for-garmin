use rusqlite_orm::Entity;
use serde::{Deserialize, Serialize};

#[derive(Entity, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Muscle {
    name: String,
}
