use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph},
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

    // Header
    let header = Paragraph::new("Select Installation Disk")
        .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::BOTTOM));
    frame.render_widget(header, chunks[0]);

    // Disk list
    let items: Vec<ListItem> = if app.disks.is_empty() {
        vec![ListItem::new("No suitable disks found.")]
    } else {
        app.disks.iter().map(|d| {
            ListItem::new(vec![
                Line::from(vec![
                    Span::styled(
                        format!("  /dev/{}  ", d.name),
                        Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(
                        format!("{:.1} GiB  ", d.size_gib()),
                        Style::default().fg(Color::Green),
                    ),
                    Span::styled(
                        d.model.trim().to_string(),
                        Style::default().fg(Color::Gray),
                    ),
                ]),
                Line::from(vec![
                    Span::raw("    "),
                    Span::styled(
                        format!("{} existing partition(s)", d.partitions.len()),
                        Style::default().fg(Color::DarkGray),
                    ),
                    if d.removable {
                        Span::styled("  [removable]", Style::default().fg(Color::Red))
                    } else {
                        Span::raw("")
                    },
                ]),
            ])
        }).collect()
    };

    let mut list_state = ListState::default();
    list_state.select(Some(app.cursor));

    let list = List::new(items)
        .block(Block::default().borders(Borders::ALL).title(" Available Disks "))
        .highlight_style(Style::default().bg(Color::DarkGray).add_modifier(Modifier::BOLD))
        .highlight_symbol("► ");

    frame.render_stateful_widget(list, chunks[1], &mut list_state);

    // Partition preview
    let preview = if let Some(idx) = app.selected_disk {
        let disk = &app.disks[idx];
        format!(
            " GPT layout will be created on /dev/{}\n EFI: 512 MiB  |  Swap: auto  |  Root: remaining",
            disk.name
        )
    } else if app.cursor < app.disks.len() {
        let disk = &app.disks[app.cursor];
        format!(
            " GPT layout will be created on /dev/{}\n EFI: 512 MiB  |  Swap: auto  |  Root: remaining",
            disk.name
        )
    } else {
        " Select a disk to see the partition layout preview.".into()
    };

    let preview_widget = Paragraph::new(preview)
        .block(Block::default().borders(Borders::ALL).title(" Partition Preview "))
        .style(Style::default().fg(Color::Gray));
    frame.render_widget(preview_widget, chunks[2]);

    // Navigation hints
    let nav = Paragraph::new("  ↑/↓  Navigate    Enter  Confirm    Esc  Back")
        .style(Style::default().fg(Color::DarkGray));
    frame.render_widget(nav, chunks[3]);
}
