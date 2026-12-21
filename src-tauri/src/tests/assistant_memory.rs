use crate::{
    logic::assistant::helpers::memory::{
        MAX_MEMORIES, MAX_MEMORY_CHARS, forget, memories, remember,
    },
    tests::common::test_db,
};

#[tokio::test]
async fn remembers_and_forgets_in_order() {
    let pool = test_db().await;
    let knee = remember(&pool, "  Left knee hurts on deep squats ")
        .await
        .unwrap();
    let days = remember(&pool, "Trains Monday, Wednesday and Friday")
        .await
        .unwrap();

    let stored = memories(&pool).await.unwrap();
    assert_eq!(
        stored
            .iter()
            .map(|m| (m.id, m.text.as_str()))
            .collect::<Vec<_>>(),
        [
            (knee, "Left knee hurts on deep squats"),
            (days, "Trains Monday, Wednesday and Friday"),
        ]
    );
    assert!(stored.iter().all(|m| m.created > 0));

    assert!(forget(&pool, knee).await.unwrap());
    assert!(!forget(&pool, knee).await.unwrap());
    let stored = memories(&pool).await.unwrap();
    assert_eq!(stored.iter().map(|m| m.id).collect::<Vec<_>>(), [days]);
}

#[tokio::test]
async fn rejects_empty_and_long_memories() {
    let pool = test_db().await;
    assert!(remember(&pool, "   ").await.is_err());
    assert!(
        remember(&pool, &"a".repeat(MAX_MEMORY_CHARS + 1))
            .await
            .is_err()
    );
    // Counted in characters, not bytes
    assert!(remember(&pool, &"ñ".repeat(MAX_MEMORY_CHARS)).await.is_ok());
    assert_eq!(memories(&pool).await.unwrap().len(), 1);
}

#[tokio::test]
async fn memory_is_limited() {
    let pool = test_db().await;
    for i in 0..MAX_MEMORIES {
        remember(&pool, &format!("Fact {i}")).await.unwrap();
    }
    assert!(remember(&pool, "One too many").await.is_err());
    assert_eq!(memories(&pool).await.unwrap().len(), MAX_MEMORIES);
}
