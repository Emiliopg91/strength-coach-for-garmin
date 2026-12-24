use std::{
    collections::HashMap,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU32, Ordering},
    },
};

use futures_util::{FutureExt, future::BoxFuture};
use tauri::{AppHandle, Manager, Runtime};
use tauri_plugin_log::log::{error, info, warn};
use tauri_rs_ts_ipc::TsEvent;
use tokio::sync::oneshot;

use crate::{
    dto::prompts::{PromptKind, PromptRequest},
    garmin::connect::ConnectPrompter,
    utils::{events::PromptRequested, ui::show_main_window},
};

pub(in crate::logic::prompts) type Answer = Option<Vec<String>>;

/// Prompts sent to the frontend that are still waiting for an answer, by id. Clones share them.
#[derive(Default, Clone)]
pub(crate) struct Prompts {
    next_id: Arc<AtomicU32>,
    pub(in crate::logic::prompts) pending: Arc<Mutex<HashMap<u32, oneshot::Sender<Answer>>>>,
}

/// Asks the frontend of `app` for the input described by `kind` and waits for the answer. Returns
/// `None` if the user cancels or the prompt could not be shown.
pub(crate) async fn request_prompt<R: Runtime>(
    prompts: &Prompts,
    app: &AppHandle<R>,
    kind: PromptKind,
    prefill: Option<String>,
    detail: Option<String>,
) -> Answer {
    request(prompts, app, kind, prefill, detail, None, false).await
}

/// Asks the user to approve what `detail` describes, a change or going out to the web as `kind` says,
/// asked for by `conversation` of the assistant, as [`request_prompt`] does. `more_changes`
/// tells if others follow this one.
pub(crate) async fn request_confirmation<R: Runtime>(
    prompts: &Prompts,
    app: &AppHandle<R>,
    kind: PromptKind,
    conversation: Option<u32>,
    detail: String,
    more_changes: bool,
) -> Answer {
    request(
        prompts,
        app,
        kind,
        None,
        Some(detail),
        conversation,
        more_changes,
    )
    .await
}

async fn request<R: Runtime>(
    prompts: &Prompts,
    app: &AppHandle<R>,
    kind: PromptKind,
    prefill: Option<String>,
    detail: Option<String>,
    conversation: Option<u32>,
    more_changes: bool,
) -> Answer {
    let id = prompts.next_id.fetch_add(1, Ordering::Relaxed);
    let (tx, rx) = oneshot::channel();
    prompts.pending.lock().unwrap().insert(id, tx);

    info!("Requesting {:?} prompt #{}", kind, id);
    let request = PromptRequest {
        id,
        kind,
        prefill,
        detail,
        conversation,
        more_changes,
    };
    // The dialog lives in the main window, which may be minimized. A recreated window would not be
    // listening yet, so only an existing one is shown
    if app.get_webview_window("main").is_some() {
        let _ = show_main_window(app);
    }
    if let Err(e) = PromptRequested(request).emit(app) {
        error!("Error emitting prompt #{}: {}", id, e);
        prompts.pending.lock().unwrap().remove(&id);
        return None;
    }

    let answer = rx.await.ok().flatten();
    if answer.is_none() {
        warn!("Prompt #{} cancelled by the user", id);
    }
    answer
}

/// Asks for the Garmin Connect inputs through the frontend dialogs.
pub(crate) struct AppPrompter<R: Runtime> {
    prompts: Prompts,
    app: AppHandle<R>,
}

impl<R: Runtime> AppPrompter<R> {
    pub(crate) fn new(prompts: Prompts, app: AppHandle<R>) -> Self {
        Self { prompts, app }
    }
}

impl<R: Runtime> ConnectPrompter for AppPrompter<R> {
    fn credentials(
        &self,
        email: Option<String>,
        error: Option<String>,
    ) -> BoxFuture<'static, Option<(String, String)>> {
        let (prompts, app) = (self.prompts.clone(), self.app.clone());
        async move {
            let mut values =
                request_prompt(&prompts, &app, PromptKind::ConnectCredentials, email, error)
                    .await?
                    .into_iter();
            Some((values.next()?, values.next()?))
        }
        .boxed()
    }

    fn mfa_code(&self, method: String) -> BoxFuture<'static, Option<String>> {
        let (prompts, app) = (self.prompts.clone(), self.app.clone());
        async move {
            request_prompt(&prompts, &app, PromptKind::ConnectMfa, None, Some(method))
                .await?
                .into_iter()
                .next()
                .map(|code| code.trim().to_string())
                .filter(|code| !code.is_empty())
        }
        .boxed()
    }
}
