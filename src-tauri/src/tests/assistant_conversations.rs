use std::sync::Arc;

use hyper::{Request, http::request::Parts};

use crate::{
    dto::foods::Food,
    logic::assistant::helpers::{
        context::memory_changes,
        state::{Assistant, MemoryChange},
        title::clean,
    },
    mcp::{CONVERSATION_HEADER, server::conversation_id},
};

#[test]
fn conversations_are_apart_and_kept_until_closed() {
    let assistant = Assistant::default();
    assert!(assistant.conversation(1).is_none());

    let first = assistant.open(1);
    let second = assistant.open(2);
    assert!(Arc::ptr_eq(&first, &assistant.open(1)));

    // Approving every change in one doesn't approve those of the other
    first.set_answer_all(true);
    assert_eq!(first.answer_all(), Some(true));
    assert_eq!(second.answer_all(), None);

    assistant.close(1);
    assert!(assistant.conversation(1).is_none());
    assert!(assistant.conversation(2).is_some());
    assert_eq!(assistant.open(1).answer_all(), None);
}

#[test]
fn the_foods_found_last_between_calls_of_the_conversation() {
    let assistant = Assistant::default();
    assistant.open(1);
    assistant.open(2);
    let food = Food {
        id: "72038740".into(),
        name: "Queso Curado".into(),
        brand: None,
        source: "FATSECRET".into(),
        region: None,
        language: None,
        servings: vec![],
        last: None,
    };

    // Each call takes the conversation again, by its id
    let call = |id| assistant.conversation(id).unwrap();
    call(1).remember_foods(vec![food.clone()]);
    call(1).remember_foods(vec![]);
    assert_eq!(call(1).food("72038740"), Some(food));
    assert_eq!(call(1).food("1"), None);
    assert_eq!(call(2).food("72038740"), None);
}

fn saved(id: u32, text: &str) -> MemoryChange {
    MemoryChange::Saved {
        id,
        text: text.into(),
    }
}

#[test]
fn changes_in_the_memory_reach_the_other_conversations() {
    let assistant = Assistant::default();
    let first = assistant.open(1);
    let second = assistant.open(2);

    // Saved by the first one, which knows it
    assistant.memory_changed(&saved(7, "Trains at home"), Some(1));
    assert!(first.memory_changes().is_empty());
    assert_eq!(second.memory_changes(), [saved(7, "Trains at home")]);

    // Deleted by the user while the second one answers a question that told the first change
    assistant.memory_changed(&MemoryChange::Forgotten(3), None);
    second.memory_changes_told(1);
    assert_eq!(first.memory_changes(), [MemoryChange::Forgotten(3)]);
    assert_eq!(second.memory_changes(), [MemoryChange::Forgotten(3)]);
}

#[test]
fn the_note_tells_the_changes_in_the_memory() {
    assert_eq!(memory_changes(&[]), None);

    let note = memory_changes(&[
        saved(7, "Trains at home"),
        saved(8, "Sore knee"),
        MemoryChange::Forgotten(3),
        MemoryChange::Forgotten(8),
    ])
    .unwrap();
    assert!(note.contains("- [7] Trains at home"));
    assert!(note.contains("deleted: [3], [8]."));
    // Saved and then deleted
    assert!(!note.contains("Sore knee"));

    let note = memory_changes(&[MemoryChange::Forgotten(3)]).unwrap();
    assert!(!note.contains("remember now"));
}

fn parts(conversation: &str) -> Parts {
    Request::builder()
        .header(CONVERSATION_HEADER, conversation)
        .body(())
        .unwrap()
        .into_parts()
        .0
}

#[test]
fn reads_the_conversation_of_a_call() {
    assert_eq!(conversation_id(Some(&parts("42"))), Some(42));
    // The variable not replaced, as by another client
    assert_eq!(conversation_id(Some(&parts("${ST4G_CONVERSATION}"))), None);
    assert_eq!(conversation_id(None), None);
}

#[test]
fn cleans_the_title_of_the_model() {
    assert_eq!(
        clean(" **\"Dolor de hombro.\"**\n").as_deref(),
        Some("Dolor de hombro")
    );
    assert_eq!(clean("¿Más peso?").as_deref(), Some("¿Más peso?"));
    // An answer to the question, not a title
    assert_eq!(clean("Baja la carga.\n\nY descansa."), None);
    assert_eq!(clean(&"a".repeat(81)), None);
    assert_eq!(clean(" \n"), None);
}
