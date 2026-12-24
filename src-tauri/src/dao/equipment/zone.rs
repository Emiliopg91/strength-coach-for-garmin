use rusqlite_orm::{
    Entity,
    dao::Repository,
    rusqlite::Connection,
    types::{order_by::OrderBy, where_clause::Where},
};

/// A place to train at, such as home or the gym, with its own equipment.
#[derive(Entity, Clone, Debug)]
#[entity("equipment_zone")]
#[primary_key(id)]
pub struct EquipmentZone {
    /// Assigned by the database on insert; 0 until then
    #[autoincrement]
    pub id: u16,
    /// Unique
    pub name: String,
}

impl EquipmentZone {
    /// Every zone, by name.
    pub async fn get_all(conn: &Connection) -> rusqlite_orm::errors::Result<Vec<EquipmentZone>> {
        EquipmentZoneRepository::select()
            .order_by(OrderBy::Asc(entity::columns::NAME))
            .fetch_in(conn)
            .await
    }

    pub async fn get(
        conn: &Connection,
        id: u16,
    ) -> rusqlite_orm::errors::Result<Option<EquipmentZone>> {
        EquipmentZoneRepository::select_by_id_in(conn, id).await
    }

    pub async fn insert(&mut self, conn: &Connection) -> rusqlite_orm::errors::Result<()> {
        EquipmentZoneRepository::insert()
            .item(self)
            .execute_in(conn)
            .await?;
        Ok(())
    }

    /// Changes the name of the zone `id`. Returns whether there is such zone.
    pub async fn rename(
        conn: &Connection,
        id: u16,
        name: String,
    ) -> rusqlite_orm::errors::Result<bool> {
        let updated = EquipmentZoneRepository::update()
            .set(entity::columns::NAME, name.into())
            .where_(Where::Eq(entity::columns::ID, id.into()))
            .execute_in(conn)
            .await?;
        Ok(updated > 0)
    }

    /// Deletes the zone `id` with its equipment and how the exercises are loaded in it. Its workouts
    /// are left without zone.
    pub async fn delete(conn: &Connection, id: u16) -> rusqlite_orm::errors::Result<()> {
        EquipmentZoneRepository::delete()
            .where_(Where::Eq(entity::columns::ID, id.into()))
            .execute_in(conn)
            .await?;
        Ok(())
    }
}
