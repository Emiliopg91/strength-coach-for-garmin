use std::sync::Arc;

use hyper::{Request, http::request::Parts};

use crate::{
    logic::assistant::helpers::{state::Assistant, title::clean},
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
