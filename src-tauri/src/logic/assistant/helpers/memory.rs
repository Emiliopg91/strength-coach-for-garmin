//! Facts about the user the assistant keeps between conversations, which it saves and removes
//! through the MCP tools and gets at the start of each conversation.

use rusqlite_orm::database::DatabasePool;

use crate::{dao::assistant::memory::AssistantMemory, utils::time::now};

/// Memories the assistant can keep at most, so they stay a short summary.
pub(crate) const MAX_MEMORIES: usize = 100;
/// Longest a memory may be, in characters.
pub(crate) const MAX_MEMORY_CHARS: usize = 500;

/// Saves `text` as a memory, returning its id. Fails if it's empty or too long, or the memory is
/// full.
pub(crate) async fn remember(pool: &DatabasePool, text: &str) -> Result<u32, String> {
    let text = text.trim().to_string();
    if text.is_empty() {
        return Err("The memory is empty".into());
    }
    if text.chars().count() > MAX_MEMORY_CHARS {
        return Err(format!(
            "A memory holds {MAX_MEMORY_CHARS} characters at most"
        ));
    }
    pool.run_in_transaction(async move |tx| {
        if AssistantMemory::get_all(tx).await?.len() >= MAX_MEMORIES {
            return Ok(Err(format!(
                "The memory is full ({MAX_MEMORIES}): forget something first"
            )));
        }
        let mut memory = AssistantMemory {
            id: 0,
            text,
            created: now(),
        };
        memory.insert(tx).await?;
        Ok(Ok(memory.id))
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Deletes the memory `id`; returns whether there was one.
pub(crate) async fn forget(pool: &DatabasePool, id: u32) -> Result<bool, String> {
    pool.run_in_connection(async move |conn| Ok(AssistantMemory::delete(conn, id).await?))
        .await
        .map_err(|e| e.to_string())
}

/// Every memory, the oldest first.
pub(crate) async fn memories(pool: &DatabasePool) -> Result<Vec<AssistantMemory>, String> {
    pool.run_in_connection(async |conn| Ok(AssistantMemory::get_all(conn).await?))
        .await
        .map_err(|e| e.to_string())
}
