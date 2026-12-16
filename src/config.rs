//! Equivalent to `app/config.py`: paths + local network autodetection.

use std::net::Ipv4Addr;
use std::path::PathBuf;
use std::str::FromStr;

pub struct AppConfig {
    pub data_dir: PathBuf,
    pub log_dir: PathBuf,
    pub history_dir: PathBuf,
    pub db_path: PathBuf,
    pub network_cidr: Option<String>,
}

impl AppConfig {
    pub fn load(root: &std::path::Path) -> std::io::Result<Self> {
        let data_dir = root.join("data");
        let log_dir = root.join("logs");
        let history_dir = root.join("history");

        std::fs::create_dir_all(&data_dir)?;
        std::fs::create_dir_all(&log_dir)?;
        std::fs::create_dir_all(&history_dir)?;

        Ok(Self {
            db_path: data_dir.join("network_monitor.db"),
            data_dir,
            log_dir,
            history_dir,
            network_cidr: detect_network(),
        })
    }
}

/// Equivalent to `app/config.py::get_network`: finds the default-route
/// interface (via `scanner::default_interface`, which already resolves it
/// from `/proc/net/route`) and derives its network CIDR.
pub fn detect_network() -> Option<String> {
    let iface = crate::scanner::default_interface().ok()?;
    let ip = Ipv4Addr::from_str(&iface.ip).ok()?;
    let prefix = iface.prefix_len.clamp(0, 32) as u32;

    let mask: u32 = if prefix == 0 {
        0
    } else {
        u32::MAX << (32 - prefix)
    };
    let network = u32::from(ip) & mask;

    Some(format!("{}/{}", Ipv4Addr::from(network), prefix))
}
