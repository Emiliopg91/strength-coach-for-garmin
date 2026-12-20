use std::collections::HashMap;

use rusqlite_orm::{
    Entity,
    dao::Repository,
    rusqlite::Connection,
    types::{order_by::OrderBy, where_clause::Where},
};

/// A weight that can be selected on some adjustable dumbbells.
#[derive(Entity, Clone, Debug)]
#[entity("equipment_weight")]
#[primary_key(equipment, weight)]
pub struct EquipmentWeight {
    pub equipment: u16,
    /// In hundredths of a kg, of each dumbbell
    pub weight: u16,
}

impl EquipmentWeight {
    /// Selectable weights of each adjustable dumbbell by its id, the lightest first.
    pub async fn get_all(
        conn: &Connection,
    ) -> rusqlite_orm::errors::Result<HashMap<u16, Vec<u16>>> {
        let mut weights: HashMap<u16, Vec<u16>> = HashMap::new();
        for entry in EquipmentWeightRepository::select()
            .order_by(OrderBy::Asc(entity::columns::WEIGHT))
            .fetch_in(conn)
            .await?
        {
            weights
                .entry(entry.equipment)
                .or_default()
                .push(entry.weight);
        }
        Ok(weights)
    }

    /// Stores the selectable weights of `equipment`, without repeated ones, replacing those it had.
    pub async fn replace(
        conn: &Connection,
        equipment: u16,
        weights: &[u16],
    ) -> rusqlite_orm::errors::Result<()> {
        EquipmentWeightRepository::delete()
            .where_(Where::Eq(entity::columns::EQUIPMENT, equipment.into()))
            .execute_in(conn)
            .await?;
        for &weight in weights {
            EquipmentWeightRepository::insert()
                .item(&mut EquipmentWeight { equipment, weight })
                .execute_in(conn)
                .await?;
        }
        Ok(())
    }
}
