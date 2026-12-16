mod app;
mod event;
mod ui;
mod widgets;

use app::{App, ScanMessage, Screen, START_MENU};
use crossterm::event::{KeyCode, KeyEventKind};
use crossterm::{
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use event::{next_event, AppEvent};
use network_monitor::{common, config, device_manager, events, monitor, scanner, storage};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::io::stdout;
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;

fn main() -> std::io::Result<()> {
    let root = std::env::current_dir()?;
    let app_config = config::AppConfig::load(&root)?;

    {
        let conn = storage::open(&app_config.db_path).expect("open db");
        storage::init_db(&conn).expect("init db");
    }

    enable_raw_mode()?;
    let mut stdout_handle = stdout();
    execute!(stdout_handle, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout_handle);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new(app_config.network_cidr.clone().unwrap_or_default());
    let result = run(&mut terminal, &mut app, &app_config.db_path);

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;

    result
}

fn run<B: ratatui::backend::Backend>(
    terminal: &mut Terminal<B>,
    app: &mut App,
    db_path: &std::path::Path,
) -> std::io::Result<()> {
    while !app.should_quit {
        terminal.draw(|frame| ui::draw(frame, app))?;

        match next_event(Duration::from_millis(120))? {
            AppEvent::Key(key) if key.kind == KeyEventKind::Press => {
                handle_key(app, key.code, db_path)
            }
            AppEvent::Key(_) => {}
            AppEvent::Tick => app.poll_scan(),
        }
    }
    Ok(())
}

fn handle_key(app: &mut App, code: KeyCode, db_path: &std::path::Path) {
    if app.screen == Screen::Start {
        handle_start_key(app, code, db_path);
        return;
    }

    match code {
        KeyCode::Char('q') => app.should_quit = true,
        KeyCode::Esc => app.goto(Screen::Start),
        KeyCode::Char('1') => app.goto(Screen::Dashboard),
        KeyCode::Char('2') => app.goto(Screen::ScanControl),
        KeyCode::Char('3') => app.goto(Screen::Alerts),
        KeyCode::Char('4') => app.goto(Screen::Reports),
        KeyCode::Char('5') => app.goto(Screen::Settings),
        KeyCode::Tab => cycle_tab(app, 1),
        KeyCode::BackTab => cycle_tab(app, -1),
        KeyCode::Char('r') if !app.scanning => start_scan(app, db_path),
        KeyCode::Char('c') if app.scanning => {
            app.cancel.cancel();
            app.status_line = "Cancelling scan...".to_string();
        }
        _ => {}
    }
}

fn handle_start_key(app: &mut App, code: KeyCode, db_path: &std::path::Path) {
    match code {
        KeyCode::Char('q') => app.should_quit = true,
        KeyCode::Up => {
            app.start_selected = app
                .start_selected
                .checked_sub(1)
                .unwrap_or(START_MENU.len() - 1);
        }
        KeyCode::Down => {
            app.start_selected = (app.start_selected + 1) % START_MENU.len();
        }
        KeyCode::Enter => match app.start_selected {
            0 => {
                app.goto(Screen::ScanControl);
                start_scan(app, db_path);
            }
            1 => app.goto(Screen::Dashboard),
            2 => app.goto(Screen::Settings),
            3 => app.should_quit = true,
            _ => {}
        },
        _ => {}
    }
}

fn cycle_tab(app: &mut App, direction: i32) {
    let idx = Screen::TABS
        .iter()
        .position(|(s, _)| *s == app.screen)
        .unwrap_or(0) as i32;
    let len = Screen::TABS.len() as i32;
    let next = ((idx + direction).rem_euclid(len)) as usize;
    app.goto(Screen::TABS[next].0);
}

fn start_scan(app: &mut App, db_path: &std::path::Path) {
    if app.network_cidr.is_empty() {
        app.status_line = "No network detected — can't scan.".to_string();
        return;
    }
    if app.scanning {
        return;
    }

    let (tx, rx) = mpsc::channel();
    app.scan_rx = Some(rx);
    app.scanning = true;
    app.scan_started_at = Some(std::time::Instant::now());
    app.status_line = format!("Scanning {}...", app.network_cidr);
    app.cancel = common::concurrency::CancelToken::new();

    let cidr = app.network_cidr.clone();
    let cancel = app.cancel.clone();
    let known_devices = app.devices.clone();
    let db_path: PathBuf = db_path.to_path_buf();

    std::thread::spawn(move || {
        let result = run_scan_pipeline(&cidr, &cancel, known_devices, &db_path);
        let message = match result {
            Ok((devices, events)) => ScanMessage::Finished { devices, events },
            Err(err) => ScanMessage::Failed(err),
        };
        let _ = tx.send(message);
    });
}

fn run_scan_pipeline(
    cidr: &str,
    cancel: &common::concurrency::CancelToken,
    known_devices: Vec<common::Device>,
    db_path: &std::path::Path,
) -> Result<(Vec<common::Device>, Vec<common::Event>), String> {
    if !scanner::has_raw_socket_privileges() {
        return Err(
            "missing raw-socket privileges — run as root or `setcap cap_net_raw,cap_net_admin=eip`"
                .to_string(),
        );
    }

    let scanned = scanner::scan_network(cidr, cancel)?;
    let merged = device_manager::merge(&known_devices, scanned);

    let diff = monitor::compare_devices(&known_devices, &merged);
    let events = events::evaluate(&diff);

    let mut conn = storage::open(db_path).map_err(|e| e.to_string())?;
    storage::save_devices(&mut conn, &merged).map_err(|e| e.to_string())?;

    Ok((merged, events))
}
