pub mod alerts;
pub mod control_panel;
pub mod dashboard;
pub mod reports;
pub mod settings;

use crate::app::{App, Screen};
use crate::widgets::status_bar;
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::Frame;

pub fn draw(frame: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(1)])
        .split(frame.area());

    match app.screen {
        Screen::Dashboard => dashboard::draw(frame, app, chunks[0]),
        Screen::ScanControl => control_panel::draw(frame, app, chunks[0]),
        Screen::Alerts => alerts::draw(frame, app, chunks[0]),
        Screen::Reports => reports::draw(frame, app, chunks[0]),
        Screen::Settings => settings::draw(frame, app, chunks[0]),
    }

    status_bar::render(frame, chunks[1], &app.status_line);
}
