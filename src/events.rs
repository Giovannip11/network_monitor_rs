//! Turns a `monitor::DeviceDiff` into user-facing events/alerts.
//! New module: the Python version only logged via `app/logger.py`;
//! here it's split out so the interface layer can subscribe to alerts
//! independently of logging.

use crate::common::{Event, EventKind};
use crate::monitor::DeviceDiff;

pub fn evaluate(diff: &DeviceDiff) -> Vec<Event> {
    let mut events = Vec::new();

    for ip in &diff.new_ips {
        events.push(Event {
            kind: EventKind::NewDevice,
            ip: ip.clone(),
            message: format!("New device detected: {ip}"),
            timestamp: String::new(), // TODO: fill with current timestamp
        });
    }

    for ip in &diff.removed_ips {
        events.push(Event {
            kind: EventKind::DeviceOffline,
            ip: ip.clone(),
            message: format!("Device went offline: {ip}"),
            timestamp: String::new(),
        });
    }

    // TODO: NewOpenPort events once device_manager tracks port history.
    events
}
