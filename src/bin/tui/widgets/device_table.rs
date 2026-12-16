//! Reusable scrollable/filterable device table widget.

use network_monitor::common::{Device, DeviceStatus};
use ratatui::{
    layout::{Constraint, Rect},
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, Cell, Row, Table},
    Frame,
};

pub fn render(frame: &mut Frame, area: Rect, devices: &[Device]) {
    let rows = devices.iter().map(|d| {
        let (status_text, color) = match d.status {
            DeviceStatus::Online => ("● Online", Color::Green),
            DeviceStatus::Offline => ("○ Offline", Color::Red),
            DeviceStatus::Unknown => ("? Unknown", Color::DarkGray),
        };

        let ports = if d.open_ports.is_empty() {
            "-".to_string()
        } else {
            d.open_ports
                .iter()
                .map(|p| p.to_string())
                .collect::<Vec<_>>()
                .join(",")
        };

        Row::new(vec![
            Cell::from(d.ip.clone()),
            Cell::from(if d.mac.is_empty() { "-".into() } else { d.mac.clone() }),
            Cell::from(if d.hostname.is_empty() {
                "-".into()
            } else {
                d.hostname.clone()
            }),
            Cell::from(ports),
            Cell::from(status_text).style(Style::default().fg(color)),
        ])
    });

    let widths = [
        Constraint::Length(16),
        Constraint::Length(18),
        Constraint::Length(20),
        Constraint::Length(24),
        Constraint::Length(10),
    ];

    let header = Row::new(vec!["IP", "MAC", "Hostname", "Open Ports", "Status"])
        .style(Style::default().add_modifier(Modifier::BOLD).fg(Color::Cyan));

    let title = format!(" Devices ({}) ", devices.len());

    let table = Table::new(rows, widths).header(header).block(
        Block::default()
            .borders(Borders::ALL)
            .title(title.clone())
            .border_style(Style::default().fg(Color::DarkGray)),
    );

    if devices.is_empty() {
        let empty = ratatui::widgets::Paragraph::new(
            "No devices yet. Go to the Scan tab and press 'r' to scan the network.",
        )
        .style(Style::default().fg(Color::DarkGray))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(title)
                .border_style(Style::default().fg(Color::DarkGray)),
        );
        frame.render_widget(empty, area);
    } else {
        frame.render_widget(table, area);
    }
}
