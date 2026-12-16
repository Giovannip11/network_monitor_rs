pub mod alerts;
pub mod control_panel;
pub mod dashboard;
pub mod reports;
pub mod settings;
pub mod start;

use crate::app::{App, Screen};
use crate::widgets::{header, status_bar};
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::Frame;

pub fn draw(frame: &mut Frame, app: &App) {
    if app.screen == Screen::Start {
        start::draw(frame, app, frame.area());
        return;
    }

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .split(frame.area());

    header::render(frame, chunks[0], app);

    match app.screen {
        Screen::Start => unreachable!(),
        Screen::Dashboard => dashboard::draw(frame, app, chunks[1]),
        Screen::ScanControl => control_panel::draw(frame, app, chunks[1]),
        Screen::Alerts => alerts::draw(frame, app, chunks[1]),
        Screen::Reports => reports::draw(frame, app, chunks[1]),
        Screen::Settings => settings::draw(frame, app, chunks[1]),
    }

    status_bar::render(frame, chunks[2], &app.status_line);
}
