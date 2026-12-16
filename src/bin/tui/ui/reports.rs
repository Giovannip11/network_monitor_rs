//! Scan history + PDF export. Equivalent to `gui/reports.py`.

use crate::app::App;
use ratatui::{
    layout::Rect,
    style::{Color, Style},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

pub fn draw(frame: &mut Frame, app: &App, area: Rect) {
    let body = format!(
        "Last scan loaded {} device(s).\n\n\
         TODO: list of past scans (analysis::get_scan_history) and PDF export via 'e'.",
        app.devices.len()
    );
    let widget = Paragraph::new(body)
        .style(Style::default().fg(Color::White))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Reports ")
                .border_style(Style::default().fg(Color::DarkGray)),
        );
    frame.render_widget(widget, area);
}
