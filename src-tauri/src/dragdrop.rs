//! Files dropped from Explorer, read through WebView2's own drop handling.
//!
//! Tauri's drop handler registers OLE drop targets on the webview's child
//! windows once, when the window is created; WebView2 recreates some of
//! those windows (in other processes), so drops onto windows opened later
//! were accepted only some of the time. Instead, the page handles the HTML
//! `drop` event itself and hands the dropped `File` objects to
//! `chrome.webview.postMessageWithAdditionalObjects("stash-drop:<json>")`;
//! WebView2 turns them into `ICoreWebView2File`s that carry the real path.
//! The paths go back to the page as a `stash-drop-paths` event with the
//! same JSON, one per file in the order sent, empty for a file that has
//! none: one that exists only in the drag, like an image off a web page,
//! which the page then reads itself (#59). Every drop gets an answer, so
//! the page also sends drops without files, for the log.

use serde::Serialize;
use tauri::{Emitter, EventTarget, Manager, WebviewWindow};

use crate::state::AppState;

pub const MESSAGE_PREFIX: &str = "stash-drop:";
pub const EVENT: &str = "stash-drop-paths";

#[derive(Serialize, Clone)]
struct Dropped {
    /// What the page sent with the files (drop position, target).
    info: serde_json::Value,
    paths: Vec<String>,
}

/// The JSON after the prefix, if `message` is one of ours.
fn parse(message: &str) -> Option<serde_json::Value> {
    let json = message.strip_prefix(MESSAGE_PREFIX)?;
    serde_json::from_str(json).ok()
}

/// The drag's formats as the page listed them, for the log: what an app
/// hands over is the first thing to know when a drop from it does nothing.
/// They come from that app, so only a few, short and plain.
fn formats(info: &serde_json::Value) -> String {
    let list: Vec<String> = info
        .get("types")
        .and_then(|t| t.as_array())
        .map(|types| {
            types
                .iter()
                .filter_map(|t| t.as_str())
                .take(12)
                .map(|t| {
                    t.chars()
                        .filter(|c| c.is_ascii_alphanumeric() || "/+-._ ".contains(*c))
                        .take(60)
                        .collect()
                })
                .collect()
        })
        .unwrap_or_default();
    if list.is_empty() {
        "none".into()
    } else {
        list.join(", ")
    }
}

/// Let `window` receive file drops. Call once per window, after creating it.
pub fn attach(window: &WebviewWindow) {
    #[cfg(windows)]
    {
        let label = window.label().to_string();
        let app = window.app_handle().clone();
        let result = window.with_webview(move |pw| {
            if let Err(e) = imp::listen(pw.controller(), move |info, paths| {
                let (app, label) = (app.clone(), label.clone());
                // Copying a file out of the temp folder can take a while.
                std::thread::spawn(move || {
                    let state = app.state::<AppState>();
                    let found = paths.iter().filter(|p| !p.is_empty()).count();
                    // Files that exist only in the drag come without objects.
                    let held = info
                        .get("files")
                        .and_then(|n| n.as_u64())
                        .map_or(paths.len(), |n| (n as usize).max(paths.len()));
                    let paths: Vec<String> = paths
                        .into_iter()
                        .map(|p| {
                            if p.is_empty() {
                                p
                            } else {
                                crate::commands_extra::keep_if_temporary(&state, p)
                            }
                        })
                        .collect();
                    log::info!(
                        "[drop] {held} file(s), {found} with a path; formats: {}",
                        formats(&info)
                    );
                    let _ = app.emit_to(
                        EventTarget::webview_window(&label),
                        EVENT,
                        Dropped { info, paths },
                    );
                });
            }) {
                log::error!("drop handler: {e}");
            }
        });
        if let Err(e) = result {
            log::error!("drop handler: {e}");
        }
    }
}

#[cfg(windows)]
mod imp {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        ICoreWebView2Controller, ICoreWebView2Controller4, ICoreWebView2File,
        ICoreWebView2FileSystemHandle, ICoreWebView2WebMessageReceivedEventArgs2,
    };
    use webview2_com::{take_pwstr, WebMessageReceivedEventHandler};
    use windows::core::{Interface, PWSTR};

    pub fn listen(
        controller: ICoreWebView2Controller,
        on_drop: impl Fn(serde_json::Value, Vec<String>) + 'static,
    ) -> windows::core::Result<()> {
        unsafe {
            // WebView2 must take the drop itself (Tauri turns this off when
            // its own handler is enabled).
            if let Ok(c4) = controller.cast::<ICoreWebView2Controller4>() {
                c4.SetAllowExternalDrop(true)?;
            }
            let webview = controller.CoreWebView2()?;
            let handler = WebMessageReceivedEventHandler::create(Box::new(move |_, args| {
                let Some(args) = args else { return Ok(()) };
                let mut raw = PWSTR::null();
                // Fails for non-string messages, which aren't ours.
                if args.TryGetWebMessageAsString(&mut raw).is_err() {
                    return Ok(());
                }
                let Some(info) = super::parse(&take_pwstr(raw)) else {
                    return Ok(());
                };
                let paths = match args.cast::<ICoreWebView2WebMessageReceivedEventArgs2>() {
                    Ok(args) => paths(&args),
                    Err(_) => Vec::new(),
                };
                on_drop(info, paths);
                Ok(())
            }));
            let mut token = 0i64;
            webview.add_WebMessageReceived(&handler, &mut token)?;
        }
        Ok(())
    }

    /// Paths of the `File` / `FileSystemHandle` objects sent with the
    /// message, in order; empty for one without a path.
    unsafe fn paths(args: &ICoreWebView2WebMessageReceivedEventArgs2) -> Vec<String> {
        let mut out = Vec::new();
        let Ok(objects) = (unsafe { args.AdditionalObjects() }) else {
            return out;
        };
        let mut count = 0u32;
        if unsafe { objects.Count(&mut count) }.is_err() {
            return out;
        }
        for i in 0..count {
            let Ok(object) = (unsafe { objects.GetValueAtIndex(i) }) else {
                out.push(String::new());
                continue;
            };
            let mut raw = PWSTR::null();
            let ok = if let Ok(file) = object.cast::<ICoreWebView2File>() {
                unsafe { file.Path(&mut raw) }.is_ok()
            } else if let Ok(handle) = object.cast::<ICoreWebView2FileSystemHandle>() {
                unsafe { handle.Path(&mut raw) }.is_ok()
            } else {
                false
            };
            out.push(if ok { take_pwstr(raw) } else { String::new() });
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_prefixed_json_messages_are_drops() {
        assert_eq!(
            parse(r#"stash-drop:{"x":1,"y":2}"#),
            Some(serde_json::json!({"x":1,"y":2}))
        );
        assert_eq!(parse(r#"{"cmd":"list_files"}"#), None);
        assert_eq!(parse("stash-drop:not json"), None);
    }

    #[test]
    fn logs_a_drags_formats_short_and_plain() {
        let info = serde_json::json!({ "types": ["Files", "text/uri-list", "x\r\n[evil] line"] });
        assert_eq!(formats(&info), "Files, text/uri-list, xevil line");
        let many = serde_json::json!({ "types": vec!["a"; 30] });
        assert_eq!(formats(&many).split(", ").count(), 12);
        assert_eq!(formats(&serde_json::json!({})), "none");
    }
}
