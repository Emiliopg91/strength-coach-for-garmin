use rusqlite_orm::Entity;
use serde::{Deserialize, Serialize};

use crate::dao::sports::{self, Sport};

/// Sport and sub-sport of the strength training activities.
pub const STRENGTH_SPORT: u8 = 10;
pub const STRENGTH_SUB_SPORT: u8 = 20;

#[derive(Entity, Clone, Serialize, Deserialize)]
#[entity("sub_sport")]
#[primary_key(sport, id)]
pub struct SubSport {
    pub sport: u8,
    pub id: u8,

    #[relationship((sport, sports::entity::columns::ID))]
    pub sport_obj: Option<Sport>,
}
