pub mod memory;

use rusqlite_orm::{
    Entity,
    dao::Repository,
    rusqlite::{
        Connection, ToSql,
        types::{FromSql, FromSqlError, FromSqlResult, ToSqlOutput, ValueRef},
    },
    types::{value::Value, where_clause::Where},
};

use crate::ai::types::{Effort, ProviderId};

impl ToSql for ProviderId {
    fn to_sql(&self) -> rusqlite_orm::rusqlite::Result<ToSqlOutput<'_>> {
        Ok(ToSqlOutput::from(self.as_str()))
    }
}

impl FromSql for ProviderId {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        value
            .as_str()?
            .parse::<ProviderId>()
            .map_err(|e| FromSqlError::Other(e.into()))
    }
}

impl From<ProviderId> for Value {
    fn from(value: ProviderId) -> Self {
        value.as_str().into()
    }
}

impl ToSql for Effort {
    fn to_sql(&self) -> rusqlite_orm::rusqlite::Result<ToSqlOutput<'_>> {
        Ok(ToSqlOutput::from(self.as_str()))
    }
}

impl FromSql for Effort {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        value
            .as_str()?
            .parse::<Effort>()
            .map_err(|e| FromSqlError::Other(e.into()))
    }
}

impl From<Effort> for Value {
    fn from(value: Effort) -> Self {
        value.as_str().into()
    }
}

/// What the user chose for an AI provider of the assistant.
#[derive(Entity, Clone, Debug, PartialEq)]
#[primary_key(provider)]
pub struct Assistant {
    pub provider: ProviderId,
    /// `None` for the default model of the provider
    pub model: Option<String>,
    pub effort: Effort,
    /// Whether the assistant uses it: one at most, none while the assistant is off
    pub active: bool,
}

impl Assistant {
    /// What is stored for `provider`, or its defaults if nothing is.
    pub async fn get(
        conn: &Connection,
        provider: ProviderId,
    ) -> rusqlite_orm::errors::Result<Self> {
        Ok(AssistantRepository::select_by_id_in(conn, provider)
            .await?
            .unwrap_or(Self {
                provider,
                model: None,
                effort: Effort::default(),
                active: false,
            }))
    }

    /// The provider the assistant uses, `None` if it's off.
    pub async fn get_active(conn: &Connection) -> rusqlite_orm::errors::Result<Option<Self>> {
        Ok(AssistantRepository::select()
            .where_(Where::Eq(entity::columns::ACTIVE, true.into()))
            .fetch_in(conn)
            .await?
            .into_iter()
            .next())
    }

    /// Stores it, replacing what was stored for the provider.
    pub async fn save(&mut self, conn: &Connection) -> rusqlite_orm::errors::Result<()> {
        AssistantRepository::insert()
            .or_replace()
            .item(self)
            .execute_in(conn)
            .await?;
        Ok(())
    }

    /// Leaves the assistant without a provider in use.
    pub async fn deactivate_all(conn: &Connection) -> rusqlite_orm::errors::Result<()> {
        AssistantRepository::update()
            .set(entity::columns::ACTIVE, false.into())
            .where_(Where::Eq(entity::columns::ACTIVE, true.into()))
            .execute_in(conn)
            .await?;
        Ok(())
    }
}
