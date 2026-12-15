#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeviceStatus {
    Online,
    Offline,
    Unknown,
}

#[derive(Debug, Clone)]
pub struct Device {
    pub ip: String,
    pub mac: String,
    pub hostname: String,
    pub vendor: String,
    pub os: String,
    pub open_ports: Vec<u16>,
    pub status: DeviceStatus,
}

#[derive(Debug, Clone)]
pub enum EventKind {
    NewDevice,
    DeviceOffline,
    NewOpenPort,
}

#[derive(Debug, Clone)]
pub struct Event {
    pub kind: EventKind,
    pub ip: String,
    pub message: String,
    pub timestamp: String,
}

#[derive(Debug, Clone)]
pub struct ScanSummary {
    pub scan_id: i64,
    pub timestamp: String,
    pub devices_online: usize,
}
