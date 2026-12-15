//! Event/alert feed. Fed by `logic/events`.

use crate::app::App;
use ratatui::{
    layout::Rect,
    widgets::{Block, Borders, List, ListItem},
    Frame,
};

pub fn draw(frame: &mut Frame, app: &App, area: Rect) {
    let items: Vec<ListItem> = if app.events.is_empty() {
        vec![ListItem::new("No events yet — run a scan with 'r'.")]
    } else {
        app.events
            .iter()
            .rev()
            .map(|e| ListItem::new(e.message.clone()))
            .collect()
    };

    let list = List::new(items).block(Block::default().borders(Borders::ALL).title("Alerts"));
    frame.render_widget(list, area);
}
