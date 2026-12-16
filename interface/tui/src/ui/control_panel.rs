//! Start/stop/cancel scan + progress. Equivalent to `gui/control_panel.py`.

use crate::app::App;
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, Gauge, Paragraph},
    Frame,
};

const SPINNER: [&str; 8] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧"];

pub fn draw(frame: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(6), Constraint::Length(3), Constraint::Min(0)])
        .split(area);

    let info = format!(
        "Network:        {}\nKnown devices:  {}\nOnline now:     {}",
        if app.network_cidr.is_empty() {
            "not detected"
        } else {
            &app.network_cidr
        },
        app.devices.len(),
        app.online_count(),
    );
    let info_widget = Paragraph::new(info).block(
        Block::default()
            .borders(Borders::ALL)
            .title(" Overview ")
            .border_style(Style::default().fg(Color::DarkGray)),
    );
    frame.render_widget(info_widget, chunks[0]);

    if app.scanning {
        let frame_idx = (app.tick_count / 2) as usize % SPINNER.len();
        let pct = ((app.tick_count % 40) * 100 / 40) as u16;
        let gauge = Gauge::default()
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(format!(" {} Scanning... ", SPINNER[frame_idx])),
            )
            .gauge_style(Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD))
            .percent(pct)
            .label("ARP discovery + SYN scan in progress");
        frame.render_widget(gauge, chunks[1]);
    } else {
        let idle = Paragraph::new("Idle").block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Status ")
                .border_style(Style::default().fg(Color::DarkGray)),
        );
        frame.render_widget(idle, chunks[1]);
    }

    draw_help(frame, chunks[2], app.scanning);
}

fn draw_help(frame: &mut Frame, area: Rect, scanning: bool) {
    let lines = if scanning {
        "  [c] Cancel current scan\n  [1..5] Switch screens while it runs in the background"
    } else {
        "  [r] Start a new scan\n  [1..5] Switch screens"
    };
    let widget = Paragraph::new(lines).block(
        Block::default()
            .borders(Borders::ALL)
            .title(" Controls ")
            .border_style(Style::default().fg(Color::DarkGray)),
    );
    frame.render_widget(widget, area);
}
