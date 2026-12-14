use crate::domain::difficulty::Difficulty;
use crate::domain::types::{Digit, Direction};
use crate::game::action::Action;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuCommand {
    Up,
    Down,
    Start,
    Pick(Difficulty),
    Quit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    Quit,
    BackToMenu,
    Play(Action),
}

#[must_use]
pub fn map_menu_key(key: KeyEvent) -> Option<MenuCommand> {
    match key.code {
        //iesire
        KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            Some(MenuCommand::Quit)
        }
        KeyCode::Char('q') | KeyCode::Esc => Some(MenuCommand::Quit),

        //selectie dificultate
        KeyCode::Up | KeyCode::Char('w' | 'k') => Some(MenuCommand::Up),
        KeyCode::Down | KeyCode::Char('s' | 'j') => Some(MenuCommand::Down),

        //start joc
        KeyCode::Enter | KeyCode::Char(' ') => Some(MenuCommand::Start),
        KeyCode::Char('1') => Some(MenuCommand::Pick(Difficulty::Easy)),
        KeyCode::Char('2') => Some(MenuCommand::Pick(Difficulty::Medium)),
        KeyCode::Char('3') => Some(MenuCommand::Pick(Difficulty::Hard)),

        _ => None,
    }
}

#[must_use]
pub fn map_game_key(key: KeyEvent) -> Option<Command> {
    match key.code {
        //iesire (inclusiv Ctrl+C in raw mode)
        KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => Some(Command::Quit),
        KeyCode::Char('q') => Some(Command::Quit),

        //inapoi in meniu
        KeyCode::Char('n') | KeyCode::Esc => Some(Command::BackToMenu),

        //navigare sageti + wasd
        KeyCode::Up | KeyCode::Char('w') => Some(Command::Play(Action::Move(Direction::Up))),
        KeyCode::Down | KeyCode::Char('s') => Some(Command::Play(Action::Move(Direction::Down))),
        KeyCode::Left | KeyCode::Char('a') => Some(Command::Play(Action::Move(Direction::Left))),
        KeyCode::Right | KeyCode::Char('d') => Some(Command::Play(Action::Move(Direction::Right))),

        //cifre 1..=9
        KeyCode::Char(c @ '1'..='9') => c
            .to_digit(10)
            .and_then(|v| u8::try_from(v).ok())
            .and_then(Digit::new)
            .map(|d| Command::Play(Action::Enter(d))),

        KeyCode::Char('0' | '.') | KeyCode::Backspace | KeyCode::Delete => {
            //stergere, mod verificare
            Some(Command::Play(Action::Clear))
        }
        KeyCode::Char('m') => Some(Command::Play(Action::ToggleCheckMode)),

        _ => None,
    }
}
