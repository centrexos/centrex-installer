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
            Constraint::Length(5),
            Constraint::Length(2),
        ])
        .split(area);

    let header = Paragraph::new("Installation Summary")
        .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::BOTTOM));
    frame.render_widget(header, chunks[0]);

    let disk_info = if let Some(idx) = app.selected_disk {
        let d = &app.disks[idx];
        format!("/dev/{}  ({:.1} GiB — {})", d.name, d.size_gib(), d.model.trim())
    } else {
        "No disk selected".into()
    };

    let desktop_str = app.config.desktop.to_string();
    let lines = vec![
        Line::from(""),
        section("Disk"),
        detail("Target", &disk_info),
        detail("Partitioning", "Automatic (GPT: EFI + swap + root)"),
        Line::from(""),
        section("System"),
        detail("OS", "CentrexOS 0.1.0"),
        detail("Locale", &app.config.locale.locale),
        detail("Timezone", &app.config.locale.timezone),
        Line::from(""),
        section("User Account"),
        detail("Name", &app.config.user.full_name),
        detail("Username", &app.config.user.username),
        detail("Hostname", &app.config.user.hostname),
        Line::from(""),
        section("Desktop"),
        detail("Environment", &desktop_str),
        Line::from(""),
        Line::from(Span::styled(
            "⚠  All data on the selected disk will be permanently erased.",
            Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
        )),
    ];

    let summary = Paragraph::new(lines)
        .block(Block::default().borders(Borders::ALL).title(" Review & Confirm "))
        .style(Style::default().fg(Color::White));
    frame.render_widget(summary, chunks[1]);

    let confirm = Paragraph::new(vec![
        Line::from(""),
        Line::from(vec![
            Span::styled("  Press ", Style::default().fg(Color::Gray)),
            Span::styled("[Enter]", Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)),
            Span::styled(" to begin installation   ", Style::default().fg(Color::Gray)),
            Span::styled("[Esc]", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
            Span::styled(" to go back", Style::default().fg(Color::Gray)),
        ]),
    ])
    .block(Block::default().borders(Borders::ALL))
    .alignment(Alignment::Left);
    frame.render_widget(confirm, chunks[2]);

    let nav = Paragraph::new("  Enter  Install    Esc  Back")
        .style(Style::default().fg(Color::DarkGray));
    frame.render_widget(nav, chunks[3]);
}

fn section(title: &str) -> Line<'static> {
    Line::from(Span::styled(
        format!("  ▸ {}:", title),
        Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
    ))
}

fn detail<'a>(key: &'a str, value: &'a str) -> Line<'a> {
    Line::from(vec![
        Span::styled(format!("      {:<14} ", key), Style::default().fg(Color::DarkGray)),
        Span::styled(value.to_string(), Style::default().fg(Color::White)),
    ])
}
