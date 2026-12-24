use rusqlite_orm::{Entity, dao::Repository, rusqlite::Connection, types::where_clause::Where};

/// Equipment an exercise is loaded with in a zone: a bar or plates without one, ballast, or the bands alone.
/// Those without an entry use none.
#[derive(Entity, Clone, Debug)]
#[entity("exercise_equipment")]
#[primary_key(ex_cat, ex_id, zone)]
pub struct ExerciseEquipment {
    #[column("exercise_category")]
    pub ex_cat: u16,
    #[column("exercise_id")]
    pub ex_id: u16,
    pub zone: u16,
    pub bar: Option<u16>,
    /// Worn full along with a bar; on its own, with the ingots that add up to the weight
    pub ballast: Option<u16>,
    /// Dumbbells held at once, sharing the weight of the exercise. `None` for the usual ones: one if
    /// the exercise is unilateral, else two
    pub dumbbells: Option<u8>,
    /// Loaded with the bands of the zone that add up to its weight, without bar nor ballast
    pub bands: bool,
    /// Loaded with the plates that add up to its weight, held without a bar. Ballast may go along
    pub plates: bool,
}

impl ExerciseEquipment {
    pub async fn get_all(
        conn: &Connection,
    ) -> rusqlite_orm::errors::Result<Vec<ExerciseEquipment>> {
        ExerciseEquipmentRepository::select().fetch_in(conn).await
    }

    pub async fn get(
        conn: &Connection,
        category: u16,
        id: u16,
        zone: u16,
    ) -> rusqlite_orm::errors::Result<Option<ExerciseEquipment>> {
        ExerciseEquipmentRepository::select_by_id_in(conn, category, id, zone).await
    }

    /// How the exercise is loaded in each zone it has equipment in.
    pub async fn get_by_exercise(
        conn: &Connection,
        category: u16,
        id: u16,
    ) -> rusqlite_orm::errors::Result<Vec<ExerciseEquipment>> {
        ExerciseEquipmentRepository::select()
            .where_(Where::And(vec![
                Where::Eq(entity::columns::EX_CAT, category.into()),
                Where::Eq(entity::columns::EX_ID, id.into()),
            ]))
            .fetch_in(conn)
            .await
    }

    /// Stores the equipment of the exercise in the zone, replacing what it had.
    pub async fn save(&mut self, conn: &Connection) -> rusqlite_orm::errors::Result<()> {
        ExerciseEquipmentRepository::insert()
            .or_replace()
            .item(self)
            .execute_in(conn)
            .await?;
        Ok(())
    }

    /// Leaves the exercise without equipment in the zone.
    pub async fn delete(
        conn: &Connection,
        category: u16,
        id: u16,
        zone: u16,
    ) -> rusqlite_orm::errors::Result<()> {
        ExerciseEquipmentRepository::delete()
            .where_(Where::And(vec![
                Where::Eq(entity::columns::EX_CAT, category.into()),
                Where::Eq(entity::columns::EX_ID, id.into()),
                Where::Eq(entity::columns::ZONE, zone.into()),
            ]))
            .execute_in(conn)
            .await?;
        Ok(())
    }
}
