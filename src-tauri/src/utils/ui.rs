//! Tauri side of the command layer: windows and dialogs. The commands (and the app setup) use it;
//! the logic gets what it needs from them as plain values and functions, and only the
//! `AppHandle` to emit events (see `utils::events`).

use std::path::{Path, PathBuf};

use tauri::{
    AppHandle, Manager, Runtime, Url, WebviewUrl, WebviewWindow, WebviewWindowBuilder,
    utils::config::WindowConfig, webview::NewWindowResponse,
};
use tauri_plugin_dialog::DialogExt;
use tokio::sync::oneshot;

use crate::{
    SettingsLock,
    dto::app::HelpPage,
    logic::{ensure_extension, safe_file_name, settings_language},
    utils::{constants, translations::translate},
    utils::{open::open, pdf},
};

/// Shows, unminimizes and focuses the main window, creating it if it was closed. Its title carries
/// the name of the profile.
pub(crate) fn show_main_window<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    let w = match app.get_webview_window("main") {
        Some(w) => w,
        None => open_window(app, "main", None)?,
    };

    let title = w.title()?;
    let suffix = format!(" - {}", *constants::PROFILE_NAME);
    if !title.ends_with(&suffix) {
        let _ = w.set_title(&format!("{title}{suffix}"));
    }

    w.show()?;
    w.unminimize()?;
    w.set_focus()?;

    Ok(())
}

/// Opens the window `label` declared in `tauri.conf.json`, with `query` appended to its URL if
/// given.
///
/// # Panics
/// If `tauri.conf.json` declares no window `label`.
pub(crate) fn open_window<R: Runtime>(
    app: &AppHandle<R>,
    label: &str,
    query: Option<&str>,
) -> tauri::Result<WebviewWindow<R>> {
    let mut config = window_config(app, label);

    if let Some(query) = query {
        config.url = WebviewUrl::App(format!("{}?{query}", config.url).into());
    }

    WebviewWindowBuilder::from_config(app, &config)?.build()
}

/// The window `label` as declared in `tauri.conf.json`.
///
/// # Panics
/// If `tauri.conf.json` declares no window `label`.
fn window_config<R: Runtime>(app: &AppHandle<R>, label: &str) -> WindowConfig {
    app.config()
        .app
        .windows
        .iter()
        .find(|w| w.label == label)
        .unwrap_or_else(|| panic!("no '{label}' window in tauri.conf.json"))
        .clone()
}

/// Label of the window with the help.
pub(crate) const HELP_WINDOW: &str = "help";

/// Shows `page` of the wiki in the help window, opening it with `title` if it isn't yet. The window
/// stays in the wiki: the links to anywhere else open in the browser. Being a remote page, it can't
/// call the commands of the app.
pub(crate) fn show_help<R: Runtime>(
    app: &AppHandle<R>,
    page: HelpPage,
    title: &str,
) -> tauri::Result<()> {
    let url: Url = format!("{}/{}", constants::WIKI_URL, page.name())
        .parse()
        .expect("the names of the pages are valid in a URL");
    if let Some(w) = app.get_webview_window(HELP_WINDOW) {
        w.navigate(url)?;
        w.unminimize()?;
        return w.set_focus();
    }

    let mut config = window_config(app, HELP_WINDOW);
    config.url = WebviewUrl::External(url);
    WebviewWindowBuilder::from_config(app, &config)?
        .title(title)
        .on_navigation(|url| {
            let stays = in_wiki(url);
            if !stays {
                open_in_browser(url);
            }
            stays
        })
        .on_new_window(|url, _| {
            open_in_browser(&url);
            NewWindowResponse::Deny
        })
        .build()?;
    Ok(())
}

/// Whether `url` is a page of the wiki, or the blank one a window may start with.
pub(crate) fn in_wiki(url: &Url) -> bool {
    url.as_str() == "about:blank"
        || url
            .as_str()
            .strip_prefix(constants::WIKI_URL)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with(['/', '#', '?']))
}

/// Opens `url` in the browser of the user, only if it's a web page.
fn open_in_browser(url: &Url) {
    if matches!(url.scheme(), "http" | "https") {
        open(url.as_str().as_ref());
    }
}

/// Asks where to save a file, starting at `default_file` and offering only files with
/// `extension`, which is appended if missing. Returns `None` if the user cancels.
pub(crate) async fn ask_save_path<R: Runtime>(
    app: &AppHandle<R>,
    default_file: &Path,
    filter_name: &str,
    extension: &str,
    title: &str,
) -> Result<Option<PathBuf>, String> {
    let mut dialog = app
        .dialog()
        .file()
        .set_title(title)
        .add_filter(filter_name, &[extension]);
    if let Some(dir) = default_file.parent() {
        dialog = dialog.set_directory(dir);
    }
    if let Some(name) = default_file.file_name() {
        dialog = dialog.set_file_name(name.to_string_lossy());
    }

    let (tx, rx) = oneshot::channel();
    dialog.save_file(move |path| {
        let _ = tx.send(path);
    });

    match rx.await.map_err(|e| e.to_string())? {
        Some(path) => Ok(Some(ensure_extension(
            path.into_path().map_err(|e| e.to_string())?,
            extension,
        ))),
        None => Ok(None),
    }
}

/// Asks for one existing file with `extension`. Returns `None` if the user cancels.
pub(crate) async fn ask_open_path<R: Runtime>(
    app: &AppHandle<R>,
    filter_name: &str,
    extension: &str,
    title: &str,
) -> Result<Option<PathBuf>, String> {
    let (tx, rx) = oneshot::channel();
    app.dialog()
        .file()
        .set_title(title)
        .add_filter(filter_name, &[extension])
        .pick_file(move |path| {
            let _ = tx.send(path);
        });

    rx.await
        .map_err(|e| e.to_string())?
        .map(|path| path.into_path().map_err(|e| e.to_string()))
        .transpose()
}

/// Asks for one or more existing files with `extension`. Empty if the user cancels.
pub(crate) async fn ask_open_paths<R: Runtime>(
    app: &AppHandle<R>,
    filter_name: &str,
    extension: &str,
    title: &str,
) -> Result<Vec<PathBuf>, String> {
    let (tx, rx) = oneshot::channel();
    app.dialog()
        .file()
        .set_title(title)
        .add_filter(filter_name, &[extension])
        .pick_files(move |paths| {
            let _ = tx.send(paths);
        });

    rx.await
        .map_err(|e| e.to_string())?
        .unwrap_or_default()
        .into_iter()
        .map(|path| path.into_path().map_err(|e| e.to_string()))
        .collect()
}

/// Asks where to save `w` as a PDF, starting at `<downloads>/<default_name>.pdf`, prints it there
/// and opens it. The window is closed once printing ends, on cancel or on error.
pub(crate) async fn print_to_pdf<R: Runtime>(
    w: WebviewWindow<R>,
    default_name: &str,
) -> Result<(), String> {
    let res = start_pdf_print(w.clone(), default_name).await;
    // On success the window is closed once the print operation ends
    if res.is_err() {
        let _ = w.close();
    }
    res
}

async fn start_pdf_print<R: Runtime>(
    w: WebviewWindow<R>,
    default_name: &str,
) -> Result<(), String> {
    let lang = settings_language(&w.state::<SettingsLock>());
    let default_file = w
        .path()
        .download_dir()
        .map_err(|e| e.to_string())?
        .join(format!("{}.pdf", safe_file_name(default_name)));

    let Some(file) = ask_save_path(
        w.app_handle(),
        &default_file,
        "PDF",
        "pdf",
        &translate("select_file_save_pdf", lang),
    )
    .await?
    else {
        // Cancelled by the user
        let _ = w.close();
        return Ok(());
    };

    pdf::print(w, file)
}
