use crate::domain::types::{Digit, Direction};
use crate::game::action::Action;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    Quit,
    Play(Action),
}

#[must_use]
pub fn map_key(key: KeyEvent) -> Option<Command> {
    match key.code {
        //iesire (ctrl c)
        KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => Some(Command::Quit),
        KeyCode::Char('q') | KeyCode::Esc => Some(Command::Quit),

        //navigare sageti + wasd
        KeyCode::Up | KeyCode::Char('w') => Some(Command::Play(Action::Move(Direction::Up))),
        KeyCode::Down | KeyCode::Char('s') => Some(Command::Play(Action::Move(Direction::Down))),
        KeyCode::Left | KeyCode::Char('a') => Some(Command::Play(Action::Move(Direction::Left))),
        KeyCode::Right | KeyCode::Char('d') => Some(Command::Play(Action::Move(Direction::Right))),

        KeyCode::Char(c @ '1'..='9') => c //cifre 1..=9
            .to_digit(10)
            .and_then(|v| u8::try_from(v).ok())
            .and_then(Digit::new)
            .map(|d| Command::Play(Action::Enter(d))),

        KeyCode::Char('0' | '.') | KeyCode::Backspace | KeyCode::Delete => {
            Some(Command::Play(Action::Clear)) //stergere, pauza, mod verificare
        }
        KeyCode::Char('p' | ' ') => Some(Command::Play(Action::TogglePause)),
        KeyCode::Char('m') => Some(Command::Play(Action::ToggleCheckMode)),

        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quit_and_ctrl_c_mapped() {
        assert_eq!(
            map_key(KeyEvent::from(KeyCode::Char('q'))),
            Some(Command::Quit)
        );
        assert_eq!(map_key(KeyEvent::from(KeyCode::Esc)), Some(Command::Quit));
        assert_eq!(
            map_key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL)),
            Some(Command::Quit)
        );
        assert_eq!(map_key(KeyEvent::from(KeyCode::Char('c'))), None);
    }

    #[test]
    fn arrows_and_vim_keys_mapped() {
        let cases = [
            (KeyCode::Up, Direction::Up),
            (KeyCode::Char('w'), Direction::Up),
            (KeyCode::Down, Direction::Down),
            (KeyCode::Char('s'), Direction::Down),
            (KeyCode::Left, Direction::Left),
            (KeyCode::Char('a'), Direction::Left),
            (KeyCode::Right, Direction::Right),
            (KeyCode::Char('d'), Direction::Right),
        ];

        for (code, dir) in cases {
            assert_eq!(
                map_key(KeyEvent::from(code)),
                Some(Command::Play(Action::Move(dir)))
            );
        }
    }

    #[test]
    fn digits_mapped() {
        for value in 1..=9_u8 {
            let ch = char::from(b'0' + value);
            let expected = Digit::new(value).unwrap();
            assert_eq!(
                map_key(KeyEvent::from(KeyCode::Char(ch))),
                Some(Command::Play(Action::Enter(expected)))
            );
        }
    }

    #[test]
    fn clear_pause_and_mode_mapped() {
        for code in [
            KeyCode::Char('0'),
            KeyCode::Char('.'),
            KeyCode::Backspace,
            KeyCode::Delete,
        ] {
            assert_eq!(
                map_key(KeyEvent::from(code)),
                Some(Command::Play(Action::Clear))
            );
        }

        assert_eq!(
            map_key(KeyEvent::from(KeyCode::Char('p'))),
            Some(Command::Play(Action::TogglePause))
        );
        assert_eq!(
            map_key(KeyEvent::from(KeyCode::Char(' '))),
            Some(Command::Play(Action::TogglePause))
        );
        assert_eq!(
            map_key(KeyEvent::from(KeyCode::Char('m'))),
            Some(Command::Play(Action::ToggleCheckMode))
        );
    }

    #[test]
    fn unknown_key_is_none() {
        assert_eq!(map_key(KeyEvent::from(KeyCode::Char('x'))), None);
    }
}
