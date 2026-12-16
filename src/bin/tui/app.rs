//! Global TUI state: which screen is active, current device list, etc.

use network_monitor::common::concurrency::CancelToken;
use network_monitor::common::{self, Device, Event};
use std::sync::mpsc::Receiver;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Start,
    Dashboard,
    ScanControl,
    Alerts,
    Reports,
    Settings,
}

impl Screen {
    pub const TABS: [(Screen, &'static str); 5] = [
        (Screen::Dashboard, "Dashboard"),
        (Screen::ScanControl, "Scan"),
        (Screen::Alerts, "Alerts"),
        (Screen::Reports, "Reports"),
        (Screen::Settings, "Settings"),
    ];
}

pub enum ScanMessage {
    Finished {
        devices: Vec<Device>,
        events: Vec<Event>,
    },
    Failed(String),
}

pub const START_MENU: [&str; 4] = [
    "Start scanning the network",
    "View last known devices",
    "Settings",
    "Quit",
];

pub struct App {
    pub screen: Screen,
    pub previous_screen: Screen,
    pub start_selected: usize,
    pub devices: Vec<Device>,
    pub events: Vec<Event>,
    pub scanning: bool,
    pub should_quit: bool,
    pub status_line: String,
    pub network_cidr: String,
    pub scan_rx: Option<Receiver<ScanMessage>>,
    pub cancel: CancelToken,
    pub tick_count: u64,
    pub scan_started_at: Option<std::time::Instant>,
}

impl App {
    pub fn new(network_cidr: String) -> Self {
        let status_line = if network_cidr.is_empty() {
            "Network not detected — check Settings".to_string()
        } else {
            format!("Network: {network_cidr}")
        };

        Self {
            screen: Screen::Start,
            previous_screen: Screen::Dashboard,
            start_selected: 0,
            devices: Vec::new(),
            events: Vec::new(),
            scanning: false,
            should_quit: false,
            status_line,
            network_cidr,
            scan_rx: None,
            cancel: CancelToken::new(),
            tick_count: 0,
            scan_started_at: None,
        }
    }

    pub fn goto(&mut self, screen: Screen) {
        if self.screen != screen {
            self.previous_screen = self.screen;
        }
        self.screen = screen;
    }

    pub fn online_count(&self) -> usize {
        self.devices
            .iter()
            .filter(|d| d.status == common::DeviceStatus::Online)
            .count()
    }

    /// Drains any pending scan result without blocking. Called every tick.
    pub fn poll_scan(&mut self) {
        self.tick_count = self.tick_count.wrapping_add(1);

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
                    "Scan complete — {online} online / {} known, {} new event(s)",
                    devices.len(),
                    events.len()
                );
                self.devices = devices;
                self.events.extend(events);
                self.scanning = false;
                self.scan_rx = None;
                self.scan_started_at = None;
            }
            Ok(ScanMessage::Failed(err)) => {
                self.status_line = format!("Scan failed: {err}");
                self.scanning = false;
                self.scan_rx = None;
                self.scan_started_at = None;
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.scanning = false;
                self.scan_rx = None;
                self.scan_started_at = None;
            }
        }
    }
}
