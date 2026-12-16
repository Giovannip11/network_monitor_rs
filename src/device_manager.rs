//! Owns device identity/classification over time.
//! Equivalent to parts of `app/utils.py` (vendor/port -> device type)
//! plus the merge logic that lived inline in `app/storage.py::save_devices`.

use crate::common::{self, Device};

pub fn classify(vendor: &str, open_ports: &[u16]) -> &'static str {
    let vendor = vendor.to_lowercase();

    if vendor.contains("ubiquiti") {
        return "Access Point";
    }
    if vendor.contains("huawei") {
        return "Router";
    }
    if open_ports.contains(&9100) {
        return "Printer";
    }
    if open_ports.contains(&445) {
        return "Windows PC";
    }
    if open_ports.contains(&22) {
        return "Linux Device";
    }
    "Unknown"
}

/// Merges freshly scanned devices into the previously known set, matched by
/// IP: a device seen again gets its fields refreshed in place, a new IP is
/// appended. Devices from `known` that are absent from `scanned` are kept
/// but the caller (via `monitor::compare_devices`) is responsible for
/// flagging them offline.
pub fn merge(known: &[Device], scanned: Vec<Device>) -> Vec<Device> {
    let mut merged = scanned;
    let scanned_ips: std::collections::HashSet<String> =
        merged.iter().map(|d| d.ip.clone()).collect();

    for old in known {
        if !scanned_ips.contains(&old.ip) {
            let mut offline = old.clone();
            offline.status = common::DeviceStatus::Offline;
            merged.push(offline);
        }
    }

    merged
}
