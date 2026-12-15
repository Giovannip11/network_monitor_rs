//! Start/stop/cancel scan + progress. Equivalent to `gui/control_panel.py`.

use crate::app::App;
use ratatui::{
    layout::Rect,
    style::{Color, Style},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

pub fn draw(frame: &mut Frame, app: &App, area: Rect) {
    let (status, color) = if app.scanning {
        ("Scanning... press 'c' to cancel", Color::Yellow)
    } else {
        ("Idle — press 'r' to scan", Color::Green)
    };

    let body = format!(
        "Network: {}\nKnown devices: {}\n\n{}",
        if app.network_cidr.is_empty() {
            "not detected"
        } else {
            &app.network_cidr
        },
        app.devices.len(),
        status
    );

    let widget = Paragraph::new(body)
        .style(Style::default().fg(color))
        .block(Block::default().borders(Borders::ALL).title("Scan Control"));

    frame.render_widget(widget, area);
}
