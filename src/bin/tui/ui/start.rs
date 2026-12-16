//! Launcher screen: banner + menu. The first thing the user sees.

use crate::app::{App, START_MENU};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, Paragraph},
    Frame,
};

const BANNER: &str = r#"
 _   _ _____ _____ _    _  ___  ____  _  __  __  __ ___  _   _ ___ _____ ___  ____
| \ | | ____|_   _| |  | |/ _ \|  _ \| |/ / |  \/  |/ _ \| \ | |_ _|_   _/ _ \|  _ \
|  \| |  _|   | | | |  | | | | | |_) | ' /  | |\/| | | | |  \| || |  | || | | | |_) |
| |\  | |___  | | | |__| | |_| |  _ <| . \  | |  | | |_| | |\  || |  | || |_| |  _ <
|_| \_|_____| |_|  \____/ \___/|_| \_\_|\_\ |_|  |_|\___/|_| \_|___| |_| \___/|_| \_\
"#;

pub fn draw(frame: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(8),
            Constraint::Length(3),
            Constraint::Min(0),
        ])
        .split(area);

    let banner = Paragraph::new(BANNER)
        .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
        .alignment(Alignment::Center);
    frame.render_widget(banner, chunks[0]);

    let subtitle = Paragraph::new(Line::from(vec![
        Span::styled("Rust + C", Style::default().fg(Color::Yellow)),
        Span::raw("  —  ARP discovery, raw-socket SYN scan, live device tracking"),
    ]))
    .alignment(Alignment::Center);
    frame.render_widget(subtitle, chunks[1]);

    let menu_area = centered_rect(50, chunks[2]);

    let items: Vec<ListItem> = START_MENU
        .iter()
        .enumerate()
        .map(|(i, label)| {
            let selected = i == app.start_selected;
            let style = if selected {
                Style::default()
                    .fg(Color::Black)
                    .bg(Color::Cyan)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::White)
            };
            let prefix = if selected { "▶ " } else { "  " };
            ListItem::new(format!("{prefix}{label}")).style(style)
        })
        .collect();

    let list = List::new(items).block(
        Block::default()
            .borders(Borders::ALL)
            .title(" Network Monitor ")
            .title_alignment(Alignment::Center)
            .border_style(Style::default().fg(Color::DarkGray)),
    );
    frame.render_widget(list, menu_area);
}

fn centered_rect(percent_x: u16, area: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length((START_MENU.len() + 2) as u16),
            Constraint::Min(0),
        ])
        .split(area);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}
