use ratatui::style::{Color, Modifier, Style};

pub const GIVEN: Style = Style::new().add_modifier(Modifier::BOLD);
pub const FILLED: Style = Style::new().fg(Color::Cyan);
pub const ERROR: Style = Style::new().fg(Color::Red).add_modifier(Modifier::BOLD);
pub const PEER: Style = Style::new().bg(Color::DarkGray);
pub const SAME_DIGIT: Style = Style::new().bg(Color::Blue);
pub const CURSOR: Style = Style::new().add_modifier(Modifier::REVERSED);
pub const BORDER: Style = Style::new().fg(Color::DarkGray);
pub const TITLE: Style = Style::new().fg(Color::Cyan).add_modifier(Modifier::BOLD);
pub const SELECTED: Style = Style::new().fg(Color::Cyan).add_modifier(Modifier::BOLD);
pub const DIM: Style = Style::new().fg(Color::DarkGray);
pub const WON: Style = Style::new().fg(Color::Green).add_modifier(Modifier::BOLD);
