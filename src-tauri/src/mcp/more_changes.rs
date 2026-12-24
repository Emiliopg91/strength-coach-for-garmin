//! Whether more changes follow the one the user is asked to confirm, so they are only offered to
//! accept or decline all of them when there are. Claude Code runs the changes one at a time, so the
//! app can't tell: every tool that changes something takes a `moreChanges` argument the model fills.

use std::sync::Arc;

use rmcp::{handler::server::router::tool::ToolRouter, model::JsonObject};
use serde_json::{Value, json};

/// Name of the argument.
pub(crate) const MORE_CHANGES_ARG: &str = "moreChanges";

const DESCRIPTION: &str = "Whether, after this call, you will make more calls that change data to \
    answer the current message, in this turn or a later one: true for all but the last of several \
    changes, false for the last or only one";

tokio::task_local! {
    /// What the call being run says.
    static MORE_CHANGES: bool;
}

/// Runs `call`, the call of a tool with `arguments`, so that [`more_changes`] tells what they say.
pub(crate) async fn with_more_changes<T>(
    arguments: Option<&JsonObject>,
    call: impl Future<Output = T>,
) -> T {
    let more = arguments
        .and_then(|a| a.get(MORE_CHANGES_ARG))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    MORE_CHANGES.scope(more, call).await
}

/// Whether more changes follow that of the call being run.
pub(crate) fn more_changes() -> bool {
    MORE_CHANGES.try_with(|more| *more).unwrap_or(false)
}

/// Adds the argument, required, to the schema of the tools of `router` that change something.
pub(crate) fn add_more_changes_argument<S>(router: &mut ToolRouter<S>) {
    for route in router.map.values_mut() {
        let read_only = route
            .attr
            .annotations
            .as_ref()
            .and_then(|a| a.read_only_hint);
        if read_only == Some(true) {
            continue;
        }
        let schema = Arc::make_mut(&mut route.attr.input_schema);
        if let Some(properties) = schema
            .entry("properties")
            .or_insert_with(|| json!({}))
            .as_object_mut()
        {
            properties.insert(
                MORE_CHANGES_ARG.into(),
                json!({ "type": "boolean", "description": DESCRIPTION }),
            );
        }
        if let Some(required) = schema
            .entry("required")
            .or_insert_with(|| json!([]))
            .as_array_mut()
        {
            required.push(MORE_CHANGES_ARG.into());
        }
    }
}
