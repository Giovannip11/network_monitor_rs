//! Bottom status bar: current status message + keybindings.

use ratatui::{layout::Rect, style::{Color, Style}, widgets::Paragraph, Frame};

pub fn render(frame: &mut Frame, area: Rect, status: &str) {
    let text = format!(
        "{status}  |  [1] Dashboard [2] Scan [3] Alerts [4] Reports [5] Settings [r] Rescan [c] Cancel [q] Quit"
    );
    let widget = Paragraph::new(text).style(Style::default().fg(Color::DarkGray));
    frame.render_widget(widget, area);
}
