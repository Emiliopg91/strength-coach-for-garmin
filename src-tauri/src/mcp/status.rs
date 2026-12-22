//! What the assistant is doing while it answers. Every tool takes a `status` argument, a few words
//! the model writes in the language of the user, which the panel of the assistant shows while the
//! tool runs.

use std::sync::Arc;

use rmcp::{handler::server::router::tool::ToolRouter, model::JsonObject};
use serde_json::{Value, json};

/// Name of the argument.
pub(crate) const STATUS_ARG: &str = "status";

/// Longest status shown, in characters.
const MAX_CHARS: usize = 80;

const DESCRIPTION: &str = "What you are doing with this call, shown to the user while it runs: a \
    few words in the language of the conversation, e.g. \"Reading the history of the bench press\"";

/// Adds the `status` argument, required, to the schema of every tool of `router`.
pub(crate) fn add_status_argument<S>(router: &mut ToolRouter<S>) {
    for route in router.map.values_mut() {
        let schema = Arc::make_mut(&mut route.attr.input_schema);
        schema.entry("type").or_insert_with(|| "object".into());
        if let Some(properties) = schema
            .entry("properties")
            .or_insert_with(|| json!({}))
            .as_object_mut()
        {
            properties.insert(
                STATUS_ARG.into(),
                json!({ "type": "string", "description": DESCRIPTION }),
            );
        }
        if let Some(required) = schema
            .entry("required")
            .or_insert_with(|| json!([]))
            .as_array_mut()
        {
            required.push(STATUS_ARG.into());
        }
    }
}

/// The status of a call with `arguments`, `None` without one.
pub(crate) fn status(arguments: Option<&JsonObject>) -> Option<String> {
    let text = arguments?.get(STATUS_ARG).and_then(Value::as_str)?.trim();
    if text.is_empty() {
        return None;
    }
    let mut status: String = text.chars().take(MAX_CHARS).collect();
    if text.chars().count() > MAX_CHARS {
        status.push('…');
    }
    Some(status)
}
