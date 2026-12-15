//! Reusable scrollable/filterable device table widget.

use common::Device;
use ratatui::{
    layout::{Constraint, Rect},
    widgets::{Block, Borders, Row, Table},
    Frame,
};

pub fn render(frame: &mut Frame, area: Rect, devices: &[Device]) {
    let rows = devices.iter().map(|d| {
        Row::new(vec![
            d.ip.clone(),
            d.hostname.clone(),
            d.vendor.clone(),
            d.os.clone(),
            format!("{:?}", d.status),
        ])
    });

    let widths = [
        Constraint::Length(16),
        Constraint::Length(20),
        Constraint::Length(20),
        Constraint::Length(16),
        Constraint::Length(10),
    ];

    let table = Table::new(rows, widths)
        .header(Row::new(vec!["IP", "Hostname", "Vendor", "OS", "Status"]))
        .block(Block::default().borders(Borders::ALL).title("Devices"));

    frame.render_widget(table, area);
}
