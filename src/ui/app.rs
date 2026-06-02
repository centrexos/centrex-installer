use ratatui::crossterm::event::{self, Event, KeyCode, KeyModifiers};
use ratatui::{DefaultTerminal, Frame};
use anyhow::Result;

use crate::config::{InstallConfig, DesktopChoice};
use crate::disk::{Disk, DiskProber, PartitionPlan};
use super::{welcome, disk as disk_ui, locale as locale_ui, user as user_ui, summary, progress};

#[derive(Debug, Clone, PartialEq)]
pub enum Screen {
    Welcome,
    DiskSelect,
    LocaleSetup,
    UserSetup,
    Summary,
    Installing,
    Done,
    Error(String),
}

pub enum AppEvent {
    Next,
    Back,
    Quit,
    Key(KeyCode, KeyModifiers),
}

pub struct App {
    pub screen: Screen,
    pub config: InstallConfig,
    pub disks: Vec<Disk>,
    pub selected_disk: Option<usize>,
    pub partition_plan: Option<PartitionPlan>,
    pub cursor: usize,
    pub input_buf: String,
    pub install_progress: u8,
    pub install_message: String,
    pub error_message: Option<String>,
}

impl App {
    pub fn new() -> Result<Self> {
        let disks = DiskProber::list_disks().unwrap_or_default();
        Ok(Self {
            screen: Screen::Welcome,
            config: InstallConfig::default(),
            disks,
            selected_disk: None,
            partition_plan: None,
            cursor: 0,
            input_buf: String::new(),
            install_progress: 0,
            install_message: String::new(),
            error_message: None,
        })
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> Result<()> {
        loop {
            terminal.draw(|frame| self.render(frame))?;

            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                        return Ok(());
                    }
                    KeyCode::Char('q') if self.screen != Screen::Installing => {
                        return Ok(());
                    }
                    _ => self.handle_key(key.code, key.modifiers),
                }
            }

            if self.screen == Screen::Done {
                return Ok(());
            }
        }
    }

    fn render(&self, frame: &mut Frame) {
        match &self.screen {
            Screen::Welcome    => welcome::render(frame, self),
            Screen::DiskSelect => disk_ui::render(frame, self),
            Screen::LocaleSetup => locale_ui::render(frame, self),
            Screen::UserSetup  => user_ui::render(frame, self),
            Screen::Summary    => summary::render(frame, self),
            Screen::Installing => progress::render(frame, self),
            Screen::Done       => progress::render_done(frame),
            Screen::Error(msg) => render_error(frame, msg),
        }
    }

    fn handle_key(&mut self, key: KeyCode, mods: KeyModifiers) {
        match &self.screen {
            Screen::Welcome    => self.handle_welcome(key),
            Screen::DiskSelect => self.handle_disk(key),
            Screen::LocaleSetup => self.handle_locale(key),
            Screen::UserSetup  => self.handle_user(key),
            Screen::Summary    => self.handle_summary(key),
            _ => {}
        }
    }

    fn handle_welcome(&mut self, key: KeyCode) {
        match key {
            KeyCode::Enter | KeyCode::Char('i') => self.screen = Screen::DiskSelect,
            _ => {}
        }
    }

    fn handle_disk(&mut self, key: KeyCode) {
        match key {
            KeyCode::Up | KeyCode::Char('k') => {
                if self.cursor > 0 { self.cursor -= 1; }
            }
            KeyCode::Down | KeyCode::Char('j') => {
                if self.cursor + 1 < self.disks.len() { self.cursor += 1; }
            }
            KeyCode::Enter => {
                if !self.disks.is_empty() {
                    self.selected_disk = Some(self.cursor);
                    let disk = &self.disks[self.cursor];
                    self.partition_plan = Some(PartitionPlan::default_uefi(
                        disk.path.clone(),
                        disk.size_gib(),
                    ));
                    self.screen = Screen::LocaleSetup;
                    self.cursor = 0;
                }
            }
            KeyCode::Esc => {
                self.screen = Screen::Welcome;
                self.cursor = 0;
            }
            _ => {}
        }
    }

    fn handle_locale(&mut self, key: KeyCode) {
        match key {
            KeyCode::Enter => {
                self.screen = Screen::UserSetup;
                self.cursor = 0;
                self.input_buf.clear();
            }
            KeyCode::Esc => {
                self.screen = Screen::DiskSelect;
                self.cursor = 0;
            }
            _ => {}
        }
    }

    fn handle_user(&mut self, key: KeyCode) {
        match key {
            KeyCode::Enter => {
                self.screen = Screen::Summary;
                self.cursor = 0;
            }
            KeyCode::Esc => {
                self.screen = Screen::LocaleSetup;
                self.cursor = 0;
            }
            _ => {}
        }
    }

    fn handle_summary(&mut self, key: KeyCode) {
        match key {
            KeyCode::Enter | KeyCode::Char('i') => {
                self.screen = Screen::Installing;
                self.install_progress = 0;
                self.install_message = "Starting installation...".into();
            }
            KeyCode::Esc => {
                self.screen = Screen::UserSetup;
            }
            _ => {}
        }
    }
}

fn render_error(frame: &mut Frame, msg: &str) {
    use ratatui::{
        layout::Alignment,
        widgets::{Block, Borders, Paragraph},
        style::{Color, Style},
    };
    let area = frame.area();
    let widget = Paragraph::new(format!("Installation Error\n\n{}", msg))
        .block(Block::default().borders(Borders::ALL).title(" Error "))
        .style(Style::default().fg(Color::Red))
        .alignment(Alignment::Center);
    frame.render_widget(widget, area);
}
