use crate::domain::types::Direction;
use crate::game::action::Action;
use ratatui::crossterm::event::{KeyCode, KeyEvent};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    Quit,
    Play(Action),
}

#[must_use]
pub fn map_key(key: KeyEvent) -> Option<Command> {
    match key.code {
        //traduce testele de baza in comenzi
        KeyCode::Char('q') | KeyCode::Esc => Some(Command::Quit),
        KeyCode::Up => Some(Command::Play(Action::Move(Direction::Up))),
        KeyCode::Down => Some(Command::Play(Action::Move(Direction::Down))),
        KeyCode::Left => Some(Command::Play(Action::Move(Direction::Left))),
        KeyCode::Right => Some(Command::Play(Action::Move(Direction::Right))),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::crossterm::event::KeyModifiers;

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    #[test]
    fn keys_mapped_correctly() {
        assert_eq!(map_key(key(KeyCode::Char('q'))), Some(Command::Quit));
        assert_eq!(map_key(key(KeyCode::Esc)), Some(Command::Quit));
        assert_eq!(
            map_key(key(KeyCode::Up)),
            Some(Command::Play(Action::Move(Direction::Up)))
        );
        assert_eq!(map_key(key(KeyCode::Char('z'))), None);
    }
}
