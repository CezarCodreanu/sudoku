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
