//! Live device table. Equivalent to `gui/monitor_screen.py`.

use crate::app::App;
use crate::widgets::device_table;
use ratatui::layout::Rect;
use ratatui::Frame;

pub fn draw(frame: &mut Frame, app: &App, area: Rect) {
    device_table::render(frame, area, &app.devices);
}
