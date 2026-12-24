pub mod weight;
pub mod zone;

use rusqlite_orm::{
    Entity,
    dao::Repository,
    rusqlite::{
        Connection, ToSql,
        types::{FromSql, FromSqlError, FromSqlResult, ToSqlOutput, ValueRef},
    },
    types::{order_by::OrderBy, value::Value, where_clause::Where},
};

/// A piece of the gym equipment of the profile, or several equal ones.
#[derive(Entity, Clone, Debug)]
#[entity("equipment")]
#[primary_key(id)]
pub struct Equipment {
    /// Assigned by the database on insert; 0 until then
    #[autoincrement]
    pub id: u16,
    /// The one it is at
    pub zone: u16,
    pub kind: EquipmentKind,
    /// Empty for plates and bands, told apart by their weight
    pub name: String,
    /// In hundredths of a kg. Of each ingot for ballast, the resistance for bands, the heaviest
    /// selectable one for adjustable dumbbells
    pub weight: u16,
    /// Units, not pairs. Ingots for ballast
    pub count: u8,
}

impl Equipment {
    /// The equipment of every zone, the heaviest first.
    pub async fn get_all(conn: &Connection) -> rusqlite_orm::errors::Result<Vec<Equipment>> {
        EquipmentRepository::select()
            .order_by(OrderBy::Desc(entity::columns::WEIGHT))
            .order_by(OrderBy::Asc(entity::columns::ID))
            .fetch_in(conn)
            .await
    }

    pub async fn get(
        conn: &Connection,
        id: u16,
    ) -> rusqlite_orm::errors::Result<Option<Equipment>> {
        EquipmentRepository::select_by_id_in(conn, id).await
    }

    pub async fn insert(&mut self, conn: &Connection) -> rusqlite_orm::errors::Result<()> {
        EquipmentRepository::insert()
            .item(self)
            .execute_in(conn)
            .await?;
        Ok(())
    }

    /// Stores the name, weight and count of the equipment `id`, whose zone and kind never
    /// change. Returns whether there is such equipment.
    pub async fn update(
        conn: &Connection,
        id: u16,
        name: String,
        weight: u16,
        count: u8,
    ) -> rusqlite_orm::errors::Result<bool> {
        let updated = EquipmentRepository::update()
            .set(entity::columns::NAME, name.into())
            .set(entity::columns::WEIGHT, weight.into())
            .set(entity::columns::COUNT, count.into())
            .where_(Where::Eq(entity::columns::ID, id.into()))
            .execute_in(conn)
            .await?;
        Ok(updated > 0)
    }

    /// Deletes the equipment `id`. The exercises using it are left without equipment.
    pub async fn delete(conn: &Connection, id: u16) -> rusqlite_orm::errors::Result<()> {
        EquipmentRepository::delete()
            .where_(Where::Eq(entity::columns::ID, id.into()))
            .execute_in(conn)
            .await?;
        Ok(())
    }
}

#[tauri_rs_ts_ipc::model]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EquipmentKind {
    /// Bar with the same plates on both sides, straight or EZ
    Barbell,
    /// Handle that plates are put on
    Dumbbell,
    /// Dumbbell whose weight is selected among those it offers, without plates
    AdjustableDumbbell,
    Plate,
    /// Load worn, such as a weight vest, made of equal ingots
    Ballast,
    /// Elastic band, its weight being its resistance. Several are used at once to add it up
    Band,
}

impl EquipmentKind {
    /// Text the kind is stored as.
    pub fn as_str(&self) -> &'static str {
        match self {
            EquipmentKind::Barbell => "Barbell",
            EquipmentKind::Dumbbell => "Dumbbell",
            EquipmentKind::AdjustableDumbbell => "AdjustableDumbbell",
            EquipmentKind::Plate => "Plate",
            EquipmentKind::Ballast => "Ballast",
            EquipmentKind::Band => "Band",
        }
    }

    /// Whether it has a name. Plates and bands are told apart by their weight.
    pub fn has_name(&self) -> bool {
        !matches!(self, EquipmentKind::Plate | EquipmentKind::Band)
    }

    /// Whether an exercise can have it as its bar.
    pub fn is_bar(&self) -> bool {
        matches!(self, EquipmentKind::Barbell) || self.is_dumbbell()
    }

    /// Whether an exercise holds one or two of them.
    pub fn is_dumbbell(&self) -> bool {
        matches!(
            self,
            EquipmentKind::Dumbbell | EquipmentKind::AdjustableDumbbell
        )
    }
}

impl ToSql for EquipmentKind {
    fn to_sql(&self) -> rusqlite_orm::rusqlite::Result<ToSqlOutput<'_>> {
        Ok(ToSqlOutput::from(self.as_str()))
    }
}

impl FromSql for EquipmentKind {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        match value.as_str()? {
            "Barbell" => Ok(EquipmentKind::Barbell),
            "Dumbbell" => Ok(EquipmentKind::Dumbbell),
            "AdjustableDumbbell" => Ok(EquipmentKind::AdjustableDumbbell),
            "Plate" => Ok(EquipmentKind::Plate),
            "Ballast" => Ok(EquipmentKind::Ballast),
            "Band" => Ok(EquipmentKind::Band),
            other => Err(FromSqlError::Other(
                format!("Invalid EquipmentKind '{other}'").into(),
            )),
        }
    }
}

impl From<EquipmentKind> for Value {
    fn from(value: EquipmentKind) -> Self {
        Value::Text(value.as_str().to_string())
    }
}
