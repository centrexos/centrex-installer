use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Margin},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Clear, Paragraph},
};
use super::app::App;

const LOGO: &str = r"
   ___            _                  ___  ____
  / __| ___ _ _  | |_  _ _ ___ __ _/ _ \/ ___|
 | (__ / -_) ' \ |  _|| '_/ -_)\ \ / // \__ \
  \___|\___||_||_| \__||_| \___/_\_\___/|___/
";

pub fn render(frame: &mut Frame, _app: &App) {
    let area = frame.area();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(15),
            Constraint::Length(6),
            Constraint::Min(0),
            Constraint::Length(3),
        ])
        .split(area);

    // Logo
    let logo = Paragraph::new(LOGO)
        .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
        .alignment(Alignment::Center);
    frame.render_widget(logo, chunks[1]);

    // Welcome text
    let text = Text::from(vec![
        Line::from(""),
        Line::from(vec![
            Span::styled("Welcome to ", Style::default().fg(Color::White)),
            Span::styled("CentrexOS Installer", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(""),
        Line::from(Span::styled(
            "This wizard will guide you through installing CentrexOS on your computer.",
            Style::default().fg(Color::Gray),
        )),
        Line::from(""),
        Line::from(Span::styled(
            "WARNING: Installation will erase all data on the selected disk.",
            Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(""),
        Line::from(vec![
            Span::styled("Press ", Style::default().fg(Color::Gray)),
            Span::styled("[Enter] / [I]", Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)),
            Span::styled(" to begin    ", Style::default().fg(Color::Gray)),
            Span::styled("[Q]", Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)),
            Span::styled(" to quit", Style::default().fg(Color::Gray)),
        ]),
    ]);

    let welcome = Paragraph::new(text)
        .block(Block::default().borders(Borders::ALL).title(" CentrexOS 0.1.0 "))
        .alignment(Alignment::Center);
    frame.render_widget(welcome, chunks[2]);

    // Status bar
    let status = Paragraph::new("Step 1 of 5  —  Welcome")
        .style(Style::default().fg(Color::DarkGray))
        .alignment(Alignment::Center);
    frame.render_widget(status, chunks[3]);
}
