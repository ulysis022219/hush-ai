//! Keep the main window from staying white.
//!
//! After a start at login the main window can appear with a white page although the page is
//! loaded and working: its WebView2 view does not draw the first time the window shows. Hush
//! itself opens the window only through `show_main`, but the window has appeared without it
//! too, so this module does not depend on who shows the window. A watcher notices every time
//! the window becomes visible (or is restored from the taskbar), tells WebView2 that it is
//! visible again, and asks the page to answer from its next frame. A page that draws no
//! frame is reloaded, at most a few times. Every step goes to the log.
use std::{
    sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering},
    thread,
    time::{Duration, Instant},
};
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};

use crate::AppState;

const LABEL: &str = "main";
/// How often the watcher looks at the window.
const POLL: Duration = Duration::from_millis(500);
/// How long the page may take to answer from a frame.
const FRAME_WAIT: Duration = Duration::from_secs(3);
/// A page that is still loading this long after start-up is stuck.
const LOAD_WAIT: Duration = Duration::from_secs(20);
/// Reloads while the window stays visible; then Hush stops trying and says so in the log.
const MAX_RELOADS: u32 = 2;

#[derive(Default)]
pub struct Paint {
    /// `show_main` is about to show the window (only for the log).
    by_hush: AtomicBool,
    /// The newest frame check and the newest one the page answered.
    asked: AtomicU64,
    answered: AtomicU64,
    /// Reloads since the window last became visible.
    reloads: AtomicU32,
}

/// `show_main` is about to show the window.
pub fn opening(app: &AppHandle) {
    app.state::<Paint>().by_hush.store(true, Ordering::Release);
}

/// Watch the main window and check it every time it becomes visible.
pub fn watch(app: AppHandle) {
    let _ = thread::Builder::new()
        .name("hush-paint-watch".into())
        .spawn(move || {
            let mut shown = false;
            loop {
                thread::sleep(POLL);
                let Some(window) = app.get_webview_window(LABEL) else {
                    continue;
                };
                let now = on_screen(&window);
                if now && !shown {
                    let by_hush = app.state::<Paint>().by_hush.swap(false, Ordering::AcqRel);
                    shown_now(&app, &window, by_hush);
                } else if !now && shown {
                    app.state::<Paint>().reloads.store(0, Ordering::Release);
                }
                shown = now;
            }
        });
}

/// The window can be seen: visible and not minimized.
fn on_screen(window: &WebviewWindow) -> bool {
    window.is_visible().unwrap_or(false) && !window.is_minimized().unwrap_or(false)
}

fn shown_now(app: &AppHandle, window: &WebviewWindow, by_hush: bool) {
    let state = app.state::<AppState>();
    let page_ready = state.page_ready.load(Ordering::Acquire);
    log::info!(
        "Main window shown ({}, page ready: {page_ready})",
        if by_hush {
            "opened by Hush"
        } else {
            "not opened by Hush"
        }
    );
    if !page_ready {
        // A page still loading right after start-up is not stuck yet: `app_ready` checks it
        // once it has started.
        if state.started.elapsed() > LOAD_WAIT {
            reload(app, window, "the page never finished starting");
        }
        return;
    }
    wake(window);
    check(app);
}

/// The window is visible already and the user asked for it again: check it once more.
pub fn recheck(app: &AppHandle) {
    let Some(window) = app.get_webview_window(LABEL) else {
        return;
    };
    if !app.state::<AppState>().page_ready.load(Ordering::Acquire) {
        if app.state::<AppState>().started.elapsed() > LOAD_WAIT {
            reload(app, &window, "the page never finished starting");
        }
        return;
    }
    wake(&window);
    check(app);
}

/// The page has started (again): check it if the window can be seen.
pub fn page_ready(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(LABEL) {
        if on_screen(&window) {
            wake(&window);
            check(app);
        }
    }
}

/// Tell WebView2 again that it is visible, and make the window lay out its view once more.
fn wake(window: &WebviewWindow) {
    #[cfg(windows)]
    {
        let _ = window.with_webview(|webview| {
            let controller = webview.controller();
            // SAFETY: plain calls on the window's own WebView2 controller, on the UI thread.
            unsafe {
                let _ = controller.SetIsVisible(false);
                let _ = controller.SetIsVisible(true);
                let _ = controller.NotifyParentWindowPositionChanged();
            }
        });
    }
    // A size change of one pixel and back redraws the view. Skipped for a maximized or full
    // screen window, which must keep its size.
    if window.is_maximized().unwrap_or(false) || window.is_fullscreen().unwrap_or(false) {
        return;
    }
    if let Ok(size) = window.inner_size() {
        let _ = window.set_size(tauri::PhysicalSize::new(size.width, size.height + 1));
        let _ = window.set_size(size);
    }
}

/// Ask the page to answer from its next frame; reload it if it does not.
fn check(app: &AppHandle) {
    let paint = app.state::<Paint>();
    let id = paint.asked.fetch_add(1, Ordering::AcqRel) + 1;
    let asked_at = Instant::now();
    let _ = app.emit_to(LABEL, "frame-check", id);
    let app = app.clone();
    let _ = thread::Builder::new()
        .name("hush-paint-check".into())
        .spawn(move || {
            thread::sleep(FRAME_WAIT);
            let paint = app.state::<Paint>();
            if paint.answered.load(Ordering::Acquire) >= id {
                return;
            }
            // A newer check runs, or the window was hidden: that one (or the next show) decides.
            if paint.asked.load(Ordering::Acquire) != id {
                return;
            }
            let Some(window) = app.get_webview_window(LABEL) else {
                return;
            };
            if !on_screen(&window) {
                return;
            }
            let reason = format!(
                "the page drew no frame in {} s",
                asked_at.elapsed().as_secs()
            );
            reload(&app, &window, &reason);
        });
}

/// The page answered frame check `id`.
pub fn answered(app: &AppHandle, id: u64) {
    let paint = app.state::<Paint>();
    let before = paint.answered.fetch_max(id, Ordering::AcqRel);
    if before < id && paint.reloads.swap(0, Ordering::AcqRel) > 0 {
        log::info!("Main window draws again");
    }
}

fn reload(app: &AppHandle, window: &WebviewWindow, reason: &str) {
    let paint = app.state::<Paint>();
    let reloads = paint.reloads.fetch_add(1, Ordering::AcqRel);
    if reloads >= MAX_RELOADS {
        if reloads == MAX_RELOADS {
            log::error!(
                "Main window still white ({reason}) after {MAX_RELOADS} reloads: restart Hush"
            );
        }
        return;
    }
    log::warn!("Main window white ({reason}): reloading the page");
    app.state::<AppState>()
        .page_ready
        .store(false, Ordering::Release);
    let _ = window.reload();
}
