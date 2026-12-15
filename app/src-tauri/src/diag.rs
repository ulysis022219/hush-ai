//! A small log file, so a problem that only shows after a restart of the computer can be
//! traced afterwards: `hush.log` in the app's log folder (on Windows
//! `%LOCALAPPDATA%\ai.hush.desktop\logs`). The previous file is kept as `hush.old.log`.
//!
//! It also watches the UI thread: when the UI thread stops answering, the window cannot draw
//! (a white window), and the log says when and for how long.
use std::{
    fs::{File, OpenOptions},
    io::Write,
    path::Path,
    sync::{mpsc, Mutex},
    thread,
    time::{Duration, Instant},
};
use tauri::AppHandle;

/// Start a new file when the current one is larger than this.
const MAX_BYTES: u64 = 1024 * 1024;
/// How long the UI thread may take to answer before the log says it is blocked.
const UI_PATIENCE: Duration = Duration::from_secs(3);

struct FileLog {
    file: Mutex<File>,
}

impl log::Log for FileLog {
    fn enabled(&self, metadata: &log::Metadata) -> bool {
        // Everything from Hush; only warnings and errors from the libraries it uses.
        metadata.level() <= log::Level::Info
            && (metadata.target().starts_with("hush") || metadata.level() <= log::Level::Warn)
    }

    fn log(&self, record: &log::Record) {
        if !self.enabled(record.metadata()) {
            return;
        }
        let line = format!(
            "{} {:<5} {}\n",
            chrono::Local::now().format("%Y-%m-%d %H:%M:%S%.3f"),
            record.level(),
            record.args()
        );
        if let Ok(mut file) = self.file.lock() {
            let _ = file.write_all(line.as_bytes());
        }
    }

    fn flush(&self) {
        if let Ok(mut file) = self.file.lock() {
            let _ = file.flush();
        }
    }
}

/// Write the log to `dir/hush.log`. Without a folder Hush runs without a log.
pub fn init(dir: &Path) {
    let _ = std::fs::create_dir_all(dir);
    let path = dir.join("hush.log");
    if std::fs::metadata(&path).is_ok_and(|m| m.len() > MAX_BYTES) {
        let _ = std::fs::rename(&path, dir.join("hush.old.log"));
    }
    let Ok(file) = OpenOptions::new().create(true).append(true).open(&path) else {
        return;
    };
    let logger = FileLog {
        file: Mutex::new(file),
    };
    if log::set_boxed_logger(Box::new(logger)).is_ok() {
        log::set_max_level(log::LevelFilter::Info);
    }
}

/// Ask the UI thread for an answer every few seconds and write down when it does not answer.
pub fn watch_ui_thread(app: AppHandle) {
    let _ = thread::Builder::new()
        .name("hush-ui-watch".into())
        .spawn(move || loop {
            thread::sleep(Duration::from_secs(2));
            let (answer, answered) = mpsc::channel();
            let asked = Instant::now();
            if app
                .run_on_main_thread(move || {
                    let _ = answer.send(());
                })
                .is_err()
            {
                // The app is closing.
                return;
            }
            if answered.recv_timeout(UI_PATIENCE).is_ok() {
                continue;
            }
            log::warn!(
                "UI thread blocked: no answer for {} s; the window cannot draw",
                UI_PATIENCE.as_secs()
            );
            match answered.recv() {
                Ok(()) => log::warn!(
                    "UI thread answered again after {:.1} s",
                    asked.elapsed().as_secs_f32()
                ),
                Err(_) => return,
            }
        });
}
