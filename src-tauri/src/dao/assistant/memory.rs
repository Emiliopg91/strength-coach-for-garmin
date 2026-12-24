use rusqlite_orm::{
    Entity,
    dao::Repository,
    rusqlite::Connection,
    types::{order_by::OrderBy, where_clause::Where},
};

/// A fact about the user the assistant remembers between conversations.
#[derive(Entity, Clone, Debug)]
#[entity("assistant_memory")]
#[primary_key(id)]
pub struct AssistantMemory {
    /// Assigned by the database on insert; 0 until then
    #[autoincrement]
    pub id: u32,
    pub text: String,
    /// UTC timestamp in seconds
    pub created: u32,
}

impl AssistantMemory {
    /// Every memory, the oldest first.
    pub async fn get_all(conn: &Connection) -> rusqlite_orm::errors::Result<Vec<AssistantMemory>> {
        AssistantMemoryRepository::select()
            .order_by(OrderBy::Asc(entity::columns::ID))
            .fetch_in(conn)
            .await
    }

    /// Stores the memory, giving it its id.
    pub async fn insert(&mut self, conn: &Connection) -> rusqlite_orm::errors::Result<()> {
        AssistantMemoryRepository::insert()
            .item(self)
            .execute_in(conn)
            .await?;
        Ok(())
    }

    /// Deletes the memory `id`; returns whether there was one.
    pub async fn delete(conn: &Connection, id: u32) -> rusqlite_orm::errors::Result<bool> {
        Ok(AssistantMemoryRepository::delete()
            .where_(Where::Eq(entity::columns::ID, id.into()))
            .execute_in(conn)
            .await?
            > 0)
    }
}
