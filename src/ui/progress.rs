use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Gauge, Paragraph},
};
use super::app::App;

pub fn render(frame: &mut Frame, app: &App) {
    let area = frame.area();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(30),
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Percentage(30),
        ])
        .split(area);

    let header = Paragraph::new("Installing CentrexOS")
        .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
        .alignment(Alignment::Center);
    frame.render_widget(header, chunks[0]);

    let gauge = Gauge::default()
        .block(Block::default().borders(Borders::ALL).title(" Progress "))
        .gauge_style(Style::default().fg(Color::Green).bg(Color::DarkGray))
        .percent(app.install_progress as u16)
        .label(format!("{}%", app.install_progress));
    frame.render_widget(gauge, chunks[1]);

    let msg = Paragraph::new(app.install_message.as_str())
        .style(Style::default().fg(Color::Gray))
        .alignment(Alignment::Center);
    frame.render_widget(msg, chunks[2]);
}

pub fn render_done(frame: &mut Frame) {
    let area = frame.area();
    let text = vec![
        Line::from(""),
        Line::from(""),
        Line::from(Span::styled(
            "✓  Installation Complete!",
            Style::default().fg(Color::Green).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(Span::styled(
            "CentrexOS has been installed successfully.",
            Style::default().fg(Color::White),
        )),
        Line::from(""),
        Line::from(Span::styled(
            "Remove the installation media and press Enter to reboot.",
            Style::default().fg(Color::Yellow),
        )),
    ];

    let widget = Paragraph::new(text)
        .block(Block::default().borders(Borders::ALL).title(" Done "))
        .alignment(Alignment::Center);
    frame.render_widget(widget, area);
}
