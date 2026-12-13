use super::input::{Command, map_key};
use crate::game::state::Game;
use ratatui::crossterm::event::KeyEvent;
use std::time::Instant;

#[derive(Debug, Clone)]
pub struct App {
    game: Game,
    should_quit: bool,
}

impl App {
    #[must_use]
    pub fn new(game: Game) -> Self {
        Self {
            game,
            should_quit: false,
        }
    }

    #[must_use]
    pub fn game(&self) -> &Game {
        &self.game
    }

    #[must_use]
    pub fn should_quit(&self) -> bool {
        self.should_quit
    }

    pub fn handle_key(&mut self, key: KeyEvent, now: Instant) {
        let Some(cmd) = map_key(key) else {
            //primeste o tasta si o aplica
            return;
        };
        match cmd {
            Command::Quit => self.should_quit = true,
            Command::Play(action) => self.game.update(action, now),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::difficulty::Difficulty;
    use crate::domain::generator::Puzzle;
    use crate::domain::grid::Grid;
    use crate::domain::types::Pos;
    use ratatui::crossterm::event::KeyCode;

    const PUZZLE: &str =
        "53..7....6..195....98....6.8...6...34..8.3..17...2...6.6....28....419..5....8..79";

    fn sample_app(now: Instant) -> App {
        let grid: Grid = PUZZLE.parse().unwrap();
        let puzzle = Puzzle::from_givens(grid, Difficulty::Medium).unwrap();
        App::new(Game::new(puzzle, now))
    }

    #[test]
    fn handle_key_moves_cursor_and_quits() {
        let now = Instant::now();
        let mut app = sample_app(now);

        assert_eq!(app.game().cursor(), Pos::new(0, 0).unwrap());
        assert!(!app.should_quit());

        app.handle_key(KeyEvent::from(KeyCode::Right), now);
        assert_eq!(app.game().cursor(), Pos::new(0, 1).unwrap());

        app.handle_key(KeyEvent::from(KeyCode::Char('q')), now);
        assert!(app.should_quit());
    }
}
