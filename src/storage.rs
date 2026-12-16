//! Equivalent to `app/storage.py`. Only this crate touches the SQLite file;
//! every other logic/interface crate goes through here.

use crate::common::{Device, DeviceStatus, ScanSummary};
use rusqlite::{params, Connection};
use std::path::Path;

pub fn open(db_path: &Path) -> rusqlite::Result<Connection> {
    let conn = Connection::open(db_path)?;
    conn.execute_batch("PRAGMA foreign_keys = ON;")?;
    Ok(conn)
}

pub fn init_db(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS devices (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            ip TEXT NOT NULL,
            mac TEXT,
            name TEXT,
            vendor TEXT,
            os TEXT
        );

        CREATE TABLE IF NOT EXISTS scan_history (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            timestamp TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS device_logs (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            scan_id INTEGER NOT NULL,
            device_id INTEGER NOT NULL,
            status TEXT NOT NULL,
            FOREIGN KEY (scan_id) REFERENCES scan_history(id) ON DELETE CASCADE,
            FOREIGN KEY (device_id) REFERENCES devices(id)
        );
        ",
    )
}

fn status_str(status: &DeviceStatus) -> &'static str {
    match status {
        DeviceStatus::Online => "Online",
        DeviceStatus::Offline => "Offline",
        DeviceStatus::Unknown => "Unknown",
    }
}

/// Equivalent to `app/storage.py::save_devices`.
pub fn save_devices(conn: &mut Connection, devices: &[Device]) -> rusqlite::Result<()> {
    let tx = conn.transaction()?;
    let timestamp = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();

    tx.execute(
        "INSERT INTO scan_history (timestamp) VALUES (?1)",
        params![timestamp],
    )?;
    let scan_id = tx.last_insert_rowid();

    for dev in devices {
        let existing_id: Option<i64> = tx
            .query_row(
                "SELECT id FROM devices WHERE ip = ?1",
                params![dev.ip],
                |r| r.get(0),
            )
            .ok();

        let device_id = if let Some(id) = existing_id {
            tx.execute(
                "UPDATE devices SET name = ?1, vendor = ?2, os = ?3, mac = ?4 WHERE id = ?5",
                params![dev.hostname, dev.vendor, dev.os, dev.mac, id],
            )?;
            id
        } else {
            tx.execute(
                "INSERT INTO devices (ip, mac, name, vendor, os) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![dev.ip, dev.mac, dev.hostname, dev.vendor, dev.os],
            )?;
            tx.last_insert_rowid()
        };

        tx.execute(
            "INSERT INTO device_logs (scan_id, device_id, status) VALUES (?1, ?2, ?3)",
            params![scan_id, device_id, status_str(&dev.status)],
        )?;
    }

    tx.commit()
}

/// Equivalent to `app/storage.py::load_devices_from_last_scan`.
pub fn load_devices_from_last_scan(conn: &Connection) -> rusqlite::Result<Vec<Device>> {
    let mut stmt = conn.prepare(
        "SELECT d.ip, d.mac, d.name, d.vendor, d.os, l.status
         FROM device_logs l
         JOIN devices d ON l.device_id = d.id
         WHERE l.scan_id = (SELECT MAX(id) FROM scan_history)",
    )?;

    let rows = stmt.query_map([], |row| {
        let status: String = row.get(5)?;
        Ok(Device {
            ip: row.get(0)?,
            mac: row.get(1)?,
            hostname: row.get(2)?,
            vendor: row.get(3)?,
            os: row.get(4)?,
            open_ports: Vec::new(),
            status: match status.as_str() {
                "Online" => DeviceStatus::Online,
                "Offline" => DeviceStatus::Offline,
                _ => DeviceStatus::Unknown,
            },
        })
    })?;

    rows.collect()
}

/// Equivalent to `app/storage.py::get_scan_history_report`.
pub fn get_scan_history(conn: &Connection) -> rusqlite::Result<Vec<ScanSummary>> {
    let mut stmt = conn.prepare(
        "SELECT h.id, h.timestamp, COUNT(l.id)
         FROM scan_history h
         LEFT JOIN device_logs l ON h.id = l.scan_id AND l.status = 'Online'
         GROUP BY h.id
         ORDER BY h.timestamp DESC",
    )?;

    let rows = stmt.query_map([], |row| {
        let devices_online: i64 = row.get(2)?;
        Ok(ScanSummary {
            scan_id: row.get(0)?,
            timestamp: row.get(1)?,
            devices_online: devices_online as usize,
        })
    })?;

    rows.collect()
}
