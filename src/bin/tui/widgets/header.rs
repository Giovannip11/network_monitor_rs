//! Top bar: app title + tab strip for the 5 main screens.

use crate::app::{App, Screen};
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::Line,
    widgets::{Block, Borders, Tabs},
    Frame,
};

pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(20), Constraint::Min(0)])
        .split(area);

    let title = Line::from(" NETWORK MONITOR ")
        .style(Style::default().fg(Color::Black).bg(Color::Cyan).add_modifier(Modifier::BOLD));
    frame.render_widget(
        ratatui::widgets::Paragraph::new(title).block(Block::default().borders(Borders::ALL)),
        chunks[0],
    );

    let titles: Vec<Line> = Screen::TABS.iter().map(|(_, label)| Line::from(*label)).collect();
    let selected = Screen::TABS
        .iter()
        .position(|(s, _)| *s == app.screen)
        .unwrap_or(0);

    let tabs = Tabs::new(titles)
        .block(Block::default().borders(Borders::ALL))
        .select(selected)
        .highlight_style(
            Style::default()
                .fg(Color::Black)
                .bg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )
        .divider(" ");

    frame.render_widget(tabs, chunks[1]);
}
