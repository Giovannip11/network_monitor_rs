//! Edit network CIDR / scan interval / monitored ports.
//! Equivalent to `gui/settings.py`.

use crate::app::App;
use ratatui::{
    layout::Rect,
    widgets::{Block, Borders, Paragraph},
    Frame,
};

pub fn draw(frame: &mut Frame, app: &App, area: Rect) {
    let body = format!(
        "Network CIDR: {}\nScanned ports: {:?}\n\n(editing not implemented yet)",
        if app.network_cidr.is_empty() {
            "not detected"
        } else {
            &app.network_cidr
        },
        scanner::NETWORK_PORTS
    );
    let widget =
        Paragraph::new(body).block(Block::default().borders(Borders::ALL).title("Settings"));
    frame.render_widget(widget, area);
}
