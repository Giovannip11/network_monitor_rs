//! Stats/trends over scan history. Equivalent to
//! `app/storage.py::get_report_stats` plus room to grow
//! (per-device uptime, trend lines, etc.) without bloating `storage`.

use rusqlite::Connection;

pub struct ReportStats {
    pub total_scans: i64,
    pub total_devices: i64,
}

pub fn get_report_stats(conn: &Connection) -> rusqlite::Result<ReportStats> {
    let total_scans: i64 = conn.query_row("SELECT COUNT(*) FROM scan_history", [], |r| r.get(0))?;
    let total_devices: i64 = conn.query_row("SELECT COUNT(*) FROM devices", [], |r| r.get(0))?;

    Ok(ReportStats {
        total_scans,
        total_devices,
    })
}
