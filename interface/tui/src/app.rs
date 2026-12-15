//! Global TUI state: which screen is active, current device list, etc.

use common::concurrency::CancelToken;
use common::{Device, Event};
use std::sync::mpsc::Receiver;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Dashboard,
    ScanControl,
    Alerts,
    Reports,
    Settings,
}

pub enum ScanMessage {
    Finished {
        devices: Vec<Device>,
        events: Vec<Event>,
    },
    Failed(String),
}

pub struct App {
    pub screen: Screen,
    pub devices: Vec<Device>,
    pub events: Vec<Event>,
    pub scanning: bool,
    pub should_quit: bool,
    pub status_line: String,
    pub network_cidr: String,
    pub scan_rx: Option<Receiver<ScanMessage>>,
    pub cancel: CancelToken,
}

impl App {
    pub fn new(network_cidr: String) -> Self {
        let status_line = if network_cidr.is_empty() {
            "Network not detected — check Settings".to_string()
        } else {
            format!("Network: {network_cidr} — press 'r' to scan")
        };

        Self {
            screen: Screen::Dashboard,
            devices: Vec::new(),
            events: Vec::new(),
            scanning: false,
            should_quit: false,
            status_line,
            network_cidr,
            scan_rx: None,
            cancel: CancelToken::new(),
        }
    }

    /// Drains any pending scan result without blocking. Called every tick.
    pub fn poll_scan(&mut self) {
        let Some(rx) = &self.scan_rx else {
            return;
        };

        match rx.try_recv() {
            Ok(ScanMessage::Finished { devices, events }) => {
                let online = devices
                    .iter()
                    .filter(|d| d.status == common::DeviceStatus::Online)
                    .count();
                self.status_line = format!(
                    "Scan complete — {online} online / {} known, {} new events",
                    devices.len(),
                    events.len()
                );
                self.devices = devices;
                self.events.extend(events);
                self.scanning = false;
                self.scan_rx = None;
            }
            Ok(ScanMessage::Failed(err)) => {
                self.status_line = format!("Scan failed: {err}");
                self.scanning = false;
                self.scan_rx = None;
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.scanning = false;
                self.scan_rx = None;
            }
        }
    }
}
