use super::input::{Command, MenuCommand, map_game_key, map_menu_key};
use crate::domain::difficulty::Difficulty;
use crate::domain::generator::generate;
use crate::game::state::{Game, Status};
use rand::Rng;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use std::time::Instant;

#[derive(Debug, Clone)]
pub enum Screen {
    Menu { selected: Difficulty },
    Game(Box<Game>),
}

#[derive(Debug, Clone)]
pub struct App<R> {
    screen: Screen,
    rng: R,
    should_quit: bool,
}

impl<R> App<R> {
    #[must_use]
    pub fn screen(&self) -> &Screen {
        &self.screen
    }

    #[must_use]
    pub fn should_quit(&self) -> bool {
        self.should_quit
    }
}

impl<R: Rng> App<R> {
    #[must_use]
    pub fn new(rng: R) -> Self {
        // porneste in meniu cu easy selectat
        Self {
            screen: Screen::Menu {
                selected: Difficulty::Easy,
            },
            rng,
            should_quit: false,
        }
    }

    pub fn handle_key(&mut self, key: KeyEvent, now: Instant) {
        //calculam tranzitia separat ca sa evitam conflictul cu borrow checker-ul
        let next_screen = match &mut self.screen {
            Screen::Menu { selected } => match map_menu_key(key) {
                Some(MenuCommand::Up) => {
                    *selected = selected.prev();
                    None
                }
                Some(MenuCommand::Down) => {
                    *selected = selected.next();
                    None
                }
                Some(MenuCommand::Start) => {
                    let puzzle = generate(*selected, &mut self.rng);
                    Some(Screen::Game(Box::new(Game::new(puzzle, now))))
                }
                Some(MenuCommand::Pick(diff)) => {
                    let puzzle = generate(diff, &mut self.rng);
                    Some(Screen::Game(Box::new(Game::new(puzzle, now))))
                }
                Some(MenuCommand::Quit) => {
                    self.should_quit = true;
                    None
                }
                None => None,
            },
            Screen::Game(game) => {
                if game.status() == Status::Won && key.code == KeyCode::Enter {
                    Some(Screen::Menu {
                        selected: game.difficulty(),
                    })
                } else {
                    match map_game_key(key) {
                        Some(Command::Quit) => {
                            self.should_quit = true;
                            None
                        }
                        Some(Command::BackToMenu) => Some(Screen::Menu {
                            selected: game.difficulty(),
                        }),
                        Some(Command::Play(action)) => {
                            game.update(action, now);
                            None
                        }
                        None => None,
                    }
                }
            }
        };

        if let Some(next) = next_screen {
            self.screen = next;
        }
    }
}
