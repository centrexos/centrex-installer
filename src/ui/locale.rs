use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Tabs},
};
use super::app::App;
use crate::config::locale::{available_locales, available_timezones};

pub fn render(frame: &mut Frame, app: &App) {
    let area = frame.area();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Percentage(45),
            Constraint::Percentage(45),
            Constraint::Length(2),
        ])
        .split(area);

    let header = Paragraph::new("Locale & Time Zone")
        .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::BOTTOM));
    frame.render_widget(header, chunks[0]);

    // Locale list
    let locales = available_locales();
    let locale_items: Vec<ListItem> = locales.iter()
        .map(|l| ListItem::new(l.as_str()))
        .collect();
    let locale_list = List::new(locale_items)
        .block(Block::default().borders(Borders::ALL).title(" Language / Locale "))
        .highlight_style(Style::default().bg(Color::DarkGray).add_modifier(Modifier::BOLD))
        .highlight_symbol("► ");
    let mut locale_state = ListState::default();
    locale_state.select(Some(0));
    frame.render_stateful_widget(locale_list, chunks[1], &mut locale_state);

    // Timezone list (show top entries)
    let timezones = available_timezones();
    let tz_items: Vec<ListItem> = timezones.iter().take(40)
        .map(|t| ListItem::new(t.as_str()))
        .collect();
    let tz_list = List::new(tz_items)
        .block(Block::default().borders(Borders::ALL).title(" Time Zone "))
        .highlight_style(Style::default().bg(Color::DarkGray).add_modifier(Modifier::BOLD))
        .highlight_symbol("► ");
    let mut tz_state = ListState::default();
    tz_state.select(Some(0));
    frame.render_stateful_widget(tz_list, chunks[2], &mut tz_state);

    let nav = Paragraph::new("  ↑/↓  Navigate    Enter  Confirm    Esc  Back")
        .style(Style::default().fg(Color::DarkGray));
    frame.render_widget(nav, chunks[3]);
}
