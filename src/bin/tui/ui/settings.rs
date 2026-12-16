//! Edit network CIDR / scan interval / monitored ports.
//! Equivalent to `gui/settings.py`.

use crate::app::App;
use network_monitor::scanner;
use ratatui::{
    layout::Rect,
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

pub fn draw(frame: &mut Frame, app: &App, area: Rect) {
    let ports = scanner::NETWORK_PORTS
        .iter()
        .map(|p| p.to_string())
        .collect::<Vec<_>>()
        .join(", ");

    let lines = vec![
        Line::from(vec![
            Span::styled("Network CIDR   ", Style::default().fg(Color::Cyan)),
            Span::raw(if app.network_cidr.is_empty() {
                "not detected".to_string()
            } else {
                app.network_cidr.clone()
            }),
        ]),
        Line::from(vec![
            Span::styled("Scanned ports  ", Style::default().fg(Color::Cyan)),
            Span::raw(ports),
        ]),
        Line::from(vec![
            Span::styled("Known devices  ", Style::default().fg(Color::Cyan)),
            Span::raw(app.devices.len().to_string()),
        ]),
        Line::from(""),
        Line::from(Span::styled(
            "(editing these values is not implemented yet)",
            Style::default().fg(Color::DarkGray),
        )),
    ];

    let widget = Paragraph::new(lines).block(
        Block::default()
            .borders(Borders::ALL)
            .title(" Settings ")
            .border_style(Style::default().fg(Color::DarkGray)),
    );
    frame.render_widget(widget, area);
}
