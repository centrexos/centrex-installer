use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
};
use super::app::App;

pub fn render(frame: &mut Frame, app: &App) {
    let area = frame.area();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(2),
        ])
        .split(area);

    let header = Paragraph::new("User Account Setup")
        .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::BOTTOM));
    frame.render_widget(header, chunks[0]);

    let fields = vec![
        ("Full Name",    &app.config.user.full_name,     "Your real name (e.g. Jane Doe)"),
        ("Username",     &app.config.user.username,      "Lowercase letters, digits, _ or -"),
        ("Hostname",     &app.config.user.hostname,      "Computer name on the network"),
    ];

    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints(vec![Constraint::Length(4); fields.len() + 2])
        .split(chunks[1]);

    for (i, (label, value, hint)) in fields.iter().enumerate() {
        let field_style = if app.cursor == i {
            Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::White)
        };

        let input_display = if value.is_empty() {
            format!("  {}", hint)
        } else {
            format!("  {}", value)
        };

        let input_style = if value.is_empty() {
            Style::default().fg(Color::DarkGray)
        } else {
            Style::default().fg(Color::Green)
        };

        let block = Block::default()
            .borders(Borders::ALL)
            .title(Span::styled(format!(" {} ", label), field_style))
            .border_style(if app.cursor == i {
                Style::default().fg(Color::Yellow)
            } else {
                Style::default().fg(Color::Gray)
            });

        let widget = Paragraph::new(input_display)
            .style(input_style)
            .block(block);

        frame.render_widget(widget, rows[i]);
    }

    // Password row
    let pw_style = if app.cursor == 3 { Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD) } else { Style::default().fg(Color::White) };
    let pw_block = Block::default()
        .borders(Borders::ALL)
        .title(Span::styled(" Password ", pw_style))
        .border_style(if app.cursor == 3 { Style::default().fg(Color::Yellow) } else { Style::default().fg(Color::Gray) });
    let pw_text = if app.config.user.password_hash.is_empty() {
        "  Enter your password"
    } else {
        "  ••••••••  (set)"
    };
    let pw_widget = Paragraph::new(pw_text)
        .style(if app.config.user.password_hash.is_empty() { Style::default().fg(Color::DarkGray) } else { Style::default().fg(Color::Green) })
        .block(pw_block);
    frame.render_widget(pw_widget, rows[3]);

    let nav = Paragraph::new("  Tab/↓  Next field    Enter  Confirm    Esc  Back")
        .style(Style::default().fg(Color::DarkGray));
    frame.render_widget(nav, chunks[2]);
}
