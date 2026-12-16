//! Printing of a window to a PDF file, through the web engine of each system.

use std::path::PathBuf;

use tauri::{Runtime, WebviewWindow};
use tauri_plugin_log::log::{error, info};

#[cfg(target_os = "linux")]
pub(super) fn print<R: Runtime>(w: WebviewWindow<R>, file: PathBuf) -> Result<(), String> {
    use webkit2gtk::{PrintOperation, PrintOperationExt};

    use crate::utils::appimage::system_command;

    let uri = format!("file://{}", file.display());
    w.clone()
        .with_webview(move |pw| {
            let settings = gtk::PrintSettings::new();
            // GTK registers its file backend under a localized name
            settings.set_printer(&gtk::glib::dgettext(Some("gtk30"), "Print to File"));
            settings.set(gtk::PRINT_SETTINGS_OUTPUT_FILE_FORMAT, Some("pdf"));
            settings.set(gtk::PRINT_SETTINGS_OUTPUT_URI, Some(&uri));

            let page_setup = gtk::PageSetup::new();
            page_setup.set_paper_size(&gtk::PaperSize::new(Some(gtk::PAPER_NAME_A4)));
            page_setup.set_top_margin(15.0, gtk::Unit::Mm);
            page_setup.set_bottom_margin(15.0, gtk::Unit::Mm);
            page_setup.set_left_margin(15.0, gtk::Unit::Mm);
            page_setup.set_right_margin(15.0, gtk::Unit::Mm);

            let op = PrintOperation::new(&pw.inner());
            op.set_print_settings(&settings);
            op.set_page_setup(&page_setup);
            op.connect_failed(move |_, e| {
                error!("PDF print failed: {e}");
            });
            // Emitted after `failed` too, so the hidden window is always released here
            op.connect_finished(move |_| {
                info!("PDF printed to {uri}");
                // Runs on the GTK main thread, so the viewer is launched without waiting for it
                let uri = uri.clone();
                tauri::async_runtime::spawn(async move {
                    let _ = tokio::process::Command::from(system_command("xdg-open"))
                        .arg(&uri)
                        .status()
                        .await;
                });
                let _ = w.close();
            });
            op.print();
        })
        .map_err(|e| e.to_string())
}

/// Chromium applies the `@page` margins of Report.css, none, instead of those of the print settings,
/// so they are set there as well. It also leaves less height to the cover than WebKitGTK: the 267mm
/// an A4 page has between the margins.
#[cfg(windows)]
const PAGE_STYLE_SCRIPT: &str = r#"
    document.head.appendChild(document.createElement("style")).textContent =
        "@page { size: A4; margin: 15mm; } .report-cover { height: 266mm; }";
"#;

#[cfg(windows)]
pub(super) fn print<R: Runtime>(w: WebviewWindow<R>, file: PathBuf) -> Result<(), String> {
    use webview2_com::ExecuteScriptCompletedHandler;
    use windows::core::{HSTRING, Result};

    // The hidden window is always released at the end, whichever the step it ends in
    fn end<R: Runtime>(w: &WebviewWindow<R>, res: Result<()>) {
        if let Err(e) = res {
            error!("PDF print failed: {e}");
            let _ = w.close();
        }
    }

    w.clone()
        .with_webview(move |pw| {
            let window = w.clone();
            let start = || -> Result<()> {
                let webview = unsafe { pw.controller().CoreWebView2() }?;
                let environment = pw.environment();
                let styled = ExecuteScriptCompletedHandler::create(Box::new({
                    let webview = webview.clone();
                    move |res, _| {
                        let res = res.and_then(|()| print_styled(&w, &webview, &environment, file));
                        end(&w, res);
                        Ok(())
                    }
                }));
                unsafe { webview.ExecuteScript(&HSTRING::from(PAGE_STYLE_SCRIPT), &styled) }
            };
            end(&window, start());
        })
        .map_err(|e| e.to_string())
}

/// Prints the page of `w`, already styled for it, to `file`, opens it and closes the window. Those
/// two only if it starts, which is what it returns.
#[cfg(windows)]
fn print_styled<R: Runtime>(
    w: &WebviewWindow<R>,
    webview: &webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2,
    environment: &webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Environment,
    file: PathBuf,
) -> windows::core::Result<()> {
    use webview2_com::{
        Microsoft::Web::WebView2::Win32::{ICoreWebView2_7, ICoreWebView2Environment6},
        PrintToPdfCompletedHandler,
    };
    use windows::core::{HSTRING, Interface};

    const MM_PER_INCH: f64 = 25.4;
    const MARGIN: f64 = 15.0 / MM_PER_INCH;

    let path = HSTRING::from(file.as_path());
    let w = w.clone();
    let printed = PrintToPdfCompletedHandler::create(Box::new(move |res, written| {
        match res {
            Ok(()) if written => {
                info!("PDF printed to {}", file.display());
                open_file(&file);
            }
            // As when another program has the file open
            Ok(()) => error!("PDF print failed: could not write {}", file.display()),
            Err(e) => error!("PDF print failed: {e}"),
        }
        let _ = w.close();
        Ok(())
    }));

    unsafe {
        let settings = environment
            .cast::<ICoreWebView2Environment6>()?
            .CreatePrintSettings()?;
        settings.SetPageWidth(210.0 / MM_PER_INCH)?;
        settings.SetPageHeight(297.0 / MM_PER_INCH)?;
        settings.SetMarginTop(MARGIN)?;
        settings.SetMarginBottom(MARGIN)?;
        settings.SetMarginLeft(MARGIN)?;
        settings.SetMarginRight(MARGIN)?;
        settings.SetShouldPrintBackgrounds(true)?;
        settings.SetShouldPrintHeaderAndFooter(false)?;

        webview
            .cast::<ICoreWebView2_7>()?
            .PrintToPdf(&path, &settings, &printed)
    }
}

/// Opens `file` with the program the user has for its type.
#[cfg(windows)]
fn open_file(file: &std::path::Path) {
    use windows::{
        Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL},
        core::{HSTRING, PCWSTR, w},
    };

    let path = HSTRING::from(file);
    let res = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            &path,
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    // An error code under 32, else a meaningless handle
    if res.0 as usize <= 32 {
        error!(
            "Could not open {}: error {}",
            file.display(),
            res.0 as usize
        );
    }
}
