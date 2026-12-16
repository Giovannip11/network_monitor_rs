//! Non-interactive entry point. Equivalent to `main.py` without the GUI.
//! Also useful to sanity-check the scan pipeline without a full-screen TUI.

use clap::{Parser, Subcommand};
use network_monitor::common::concurrency::CancelToken;
use network_monitor::{config, device_manager, events, monitor, scanner, storage};

#[derive(Parser)]
#[command(name = "network-monitor-cli")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Run a single scan of the local network and print results.
    Scan,
    /// Generate a PDF report from the last scan.
    Report,
}

fn main() {
    let cli = Cli::parse();

    let root = std::env::current_dir().expect("cwd");
    let app_config = config::AppConfig::load(&root).expect("failed to prepare app directories");

    let mut conn = storage::open(&app_config.db_path).expect("open db");
    storage::init_db(&conn).expect("init db");

    match cli.command {
        Command::Scan => {
            let Some(cidr) = &app_config.network_cidr else {
                println!("Error: Could not automatically detect local network.");
                return;
            };
            println!("Network detected: {cidr}");

            if !scanner::has_raw_socket_privileges() {
                println!(
                    "Error: need raw-socket privileges. Run with sudo, or:\n  sudo setcap cap_net_raw,cap_net_admin=eip {}",
                    std::env::current_exe().unwrap().display()
                );
                return;
            }

            let known = storage::load_devices_from_last_scan(&conn).unwrap_or_default();
            let cancel = CancelToken::new();

            println!("Scanning {cidr}...");
            let scanned = scanner::scan_network(cidr, &cancel).expect("scan failed");
            let merged = device_manager::merge(&known, scanned);

            let diff = monitor::compare_devices(&known, &merged);
            for ev in events::evaluate(&diff) {
                println!("[EVENT] {}", ev.message);
            }

            for d in &merged {
                println!(
                    "{:<16} mac={:<17} status={:?} ports={:?}",
                    d.ip, d.mac, d.status, d.open_ports
                );
            }

            storage::save_devices(&mut conn, &merged).expect("save devices");
            println!("{} device(s) saved.", merged.len());
        }
        Command::Report => {
            println!("TODO: report generation not implemented yet.");
        }
    }
}
