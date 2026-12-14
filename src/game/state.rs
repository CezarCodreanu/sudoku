use std::time::{Duration, Instant};

use super::action::Action;
use super::board::{Board, Cell};
use super::timer::Stopwatch;
use crate::domain::difficulty::Difficulty;
use crate::domain::generator::Puzzle;
use crate::domain::rules::{Conflicts, find_conflicts, is_solved};
use crate::domain::types::Pos;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Playing,
    Won,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckMode {
    //cum se semnaleaza erorile
    Conflicts, //rosu doar la cifre repetate pe rand/col/careu
    Strict,    //rosu la orice cifra diferita de solutie
}

#[derive(Debug, Clone)]
pub struct Game {
    //starea unei partide
    puzzle: Puzzle,
    board: Board,
    cursor: Pos,
    status: Status,
    check_mode: CheckMode,
    timer: Stopwatch,
    conflicts: Conflicts,
}

impl Game {
    #[must_use]
    pub fn new(puzzle: Puzzle, now: Instant) -> Self {
        let board = Board::from_givens(puzzle.givens());
        let conflicts = find_conflicts(&board.to_grid());
        Self {
            puzzle,
            board,
            cursor: Pos::TOP_LEFT,
            status: Status::Playing,
            check_mode: CheckMode::Conflicts,
            timer: Stopwatch::started_at(now),
            conflicts,
        }
    }

    pub fn update(&mut self, action: Action, now: Instant) {
        //singura cale prin care se schimba starea
        match self.status {
            Status::Won => {}
            Status::Playing => self.update_playing(action, now),
        }
    }

    fn update_playing(&mut self, action: Action, now: Instant) {
        match action {
            Action::Move(dir) => self.cursor = self.cursor.step(dir), //muta cursorul
            Action::MoveTo(pos) => self.cursor = pos,
            Action::Enter(digit) => {
                //pune cifra si recalculeaza conflictele
                if self.board.set_entry(self.cursor, Some(digit)).is_ok() {
                    let grid = self.board.to_grid();
                    self.conflicts = find_conflicts(&grid);
                    if is_solved(&grid) {
                        self.status = Status::Won;
                        self.timer.pause(now);
                    }
                }
            }
            Action::Clear => {
                if self.board.set_entry(self.cursor, None).is_ok() {
                    //sterge cifra si recalculeaza conflictele
                    self.conflicts = find_conflicts(&self.board.to_grid());
                }
            }
            Action::ToggleCheckMode => {
                self.check_mode = match self.check_mode {
                    CheckMode::Conflicts => CheckMode::Strict,
                    CheckMode::Strict => CheckMode::Conflicts,
                };
            }
        }
    }

    #[must_use]
    pub fn is_error(&self, pos: Pos) -> bool {
        match self.check_mode {
            //trebuie colorata celula cu rosu
            CheckMode::Conflicts => self.conflicts.contains(pos),
            CheckMode::Strict => match self.board.get(pos) {
                Cell::Filled(digit) => self.puzzle.solution().get(pos) != Some(digit),
                Cell::Empty | Cell::Given(_) => false, //celulele date nu sunt gresite
            },
        }
    }

    #[must_use]
    pub fn board(&self) -> &Board {
        &self.board
    }

    #[must_use]
    pub fn cursor(&self) -> Pos {
        self.cursor
    }

    #[must_use]
    pub fn status(&self) -> Status {
        self.status
    }

    #[must_use]
    pub fn check_mode(&self) -> CheckMode {
        self.check_mode
    }

    #[must_use]
    pub fn difficulty(&self) -> Difficulty {
        self.puzzle.difficulty()
    }

    #[must_use]
    pub fn elapsed(&self, now: Instant) -> Duration {
        self.timer.elapsed(now)
    }
}
