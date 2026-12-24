use rusqlite_orm::Entity;

use crate::dao::muscles::{self, Muscle};

#[tauri_rs_ts_ipc::model]
#[derive(Entity, Clone)]
#[entity("muscle_exercise")]
#[index("exercise", (ex_cat, ex_id))]
#[serde(rename_all = "camelCase")]
pub struct MuscleExercise {
    pub muscle: String,
    #[column("exercise_category")]
    pub ex_cat: u16,
    #[column("exercise_id")]
    pub ex_id: u16,
    pub is_primary: bool,

    #[relationship((muscle, muscles::entity::columns::NAME))]
    #[allow(dead_code)]
    pub muscle_obj: Option<Muscle>,
}
