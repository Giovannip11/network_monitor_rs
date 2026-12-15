//! Scan history + PDF export. Equivalent to `gui/reports.py`.

use crate::app::App;
use ratatui::{
    layout::Rect,
    widgets::{Block, Borders, Paragraph},
    Frame,
};

pub fn draw(frame: &mut Frame, _app: &App, area: Rect) {
    let widget = Paragraph::new("TODO: scan history list + export PDF (press 'e')")
        .block(Block::default().borders(Borders::ALL).title("Reports"));
    frame.render_widget(widget, area);
}
