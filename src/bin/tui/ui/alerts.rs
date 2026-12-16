//! Event/alert feed. Fed by `logic/events`.

use crate::app::App;
use network_monitor::common::EventKind;
use ratatui::{
    layout::Rect,
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem},
    Frame,
};

pub fn draw(frame: &mut Frame, app: &App, area: Rect) {
    let items: Vec<ListItem> = if app.events.is_empty() {
        vec![ListItem::new(
            "No events yet — run a scan from the Scan tab ('r').",
        )
        .style(Style::default().fg(Color::DarkGray))]
    } else {
        app.events
            .iter()
            .rev()
            .map(|e| {
                let (icon, color) = match &e.kind {
                    EventKind::NewDevice => ("+", Color::Green),
                    EventKind::DeviceOffline => ("-", Color::Red),
                    EventKind::NewOpenPort => ("!", Color::Yellow),
                };
                ListItem::new(Line::from(vec![
                    Span::styled(format!(" {icon} "), Style::default().fg(color)),
                    Span::raw(e.message.clone()),
                ]))
            })
            .collect()
    };

    let title = format!(" Alerts ({}) ", app.events.len());
    let list = List::new(items).block(
        Block::default()
            .borders(Borders::ALL)
            .title(title)
            .border_style(Style::default().fg(Color::DarkGray)),
    );
    frame.render_widget(list, area);
}
