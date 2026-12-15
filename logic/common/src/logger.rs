//! Equivalent to `app/logger.py`: append-only event log file.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;

pub fn log_event(log_path: &Path, message: &str) -> std::io::Result<()> {
    let mut file = OpenOptions::new().create(true).append(true).open(log_path)?;
    // TODO: swap for `time`/`chrono` once a date-format dependency is picked.
    writeln!(file, "[unix:{:?}] {message}", std::time::SystemTime::now())
}
