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
    Paused,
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
            cursor: Pos::new(0, 0).expect("(0, 0) e valida"),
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
            Status::Paused => {
                //pe pauza merge doar TogglePause
                if action == Action::TogglePause {
                    self.status = Status::Playing;
                    self.timer.resume(now);
                }
            }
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
            Action::TogglePause => {
                self.status = Status::Paused;
                self.timer.pause(now);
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::grid::Grid;
    use crate::domain::types::{Digit, Direction};

    const PUZZLE: &str =
        "53..7....6..195....98....6.8...6...34..8.3..17...2...6.6....28....419..5....8..79";

    fn p(row: u8, col: u8) -> Pos {
        Pos::new(row, col).expect("poz valida")
    }

    fn d(value: u8) -> Digit {
        Digit::new(value).expect("cifra valida")
    }

    fn sample_game(t0: Instant) -> Game {
        let grid: Grid = PUZZLE.parse().unwrap();
        let puzzle = Puzzle::from_givens(grid, Difficulty::Medium).unwrap();
        Game::new(puzzle, t0)
    }

    fn solve_game(game: &mut Game, now: Instant) {
        let solution = game.puzzle.solution().clone();
        for pos in Pos::all() {
            if game.board().get(pos) == Cell::Empty {
                let digit = solution.get(pos).expect("solutia e completa");
                game.update(Action::MoveTo(pos), now);
                game.update(Action::Enter(digit), now);
            }
        }
    }

    #[test]
    fn new_game_ok() {
        let t0 = Instant::now();
        let game = sample_game(t0);

        assert_eq!(game.status(), Status::Playing);
        assert_eq!(game.cursor(), p(0, 0));
        assert_eq!(game.check_mode(), CheckMode::Conflicts);
        assert_eq!(game.difficulty(), Difficulty::Medium);
        assert!(Pos::all().all(|pos| !game.is_error(pos)));
    }

    #[test]
    fn cursor_move_ok() {
        let t0 = Instant::now();
        let mut game = sample_game(t0);

        game.update(Action::Move(Direction::Up), t0);
        assert_eq!(game.cursor(), p(8, 0));

        game.update(Action::MoveTo(p(4, 6)), t0);
        assert_eq!(game.cursor(), p(4, 6));
    }

    #[test]
    fn given_cell_locked() {
        let t0 = Instant::now();
        let mut game = sample_game(t0);

        game.update(Action::MoveTo(p(0, 0)), t0);
        game.update(Action::Enter(d(1)), t0);
        assert_eq!(game.board().get(p(0, 0)), Cell::Given(d(5)));

        game.update(Action::Clear, t0);
        assert_eq!(game.board().get(p(0, 0)), Cell::Given(d(5)));
    }

    #[test]
    fn enter_clear_ok() {
        let t0 = Instant::now();
        let mut game = sample_game(t0);

        game.update(Action::MoveTo(p(0, 2)), t0);
        game.update(Action::Enter(d(4)), t0);
        assert_eq!(game.board().get(p(0, 2)), Cell::Filled(d(4)));

        game.update(Action::Clear, t0);
        assert_eq!(game.board().get(p(0, 2)), Cell::Empty);
    }

    #[test]
    fn conflicts_marked() {
        let t0 = Instant::now();
        let mut game = sample_game(t0);

        game.update(Action::MoveTo(p(0, 2)), t0);
        game.update(Action::Enter(d(5)), t0);

        assert!(game.is_error(p(0, 2)));
        assert!(game.is_error(p(0, 0)));
    }

    #[test]
    fn strict_mode_ok() {
        let t0 = Instant::now();
        let mut game = sample_game(t0);

        game.update(Action::MoveTo(p(0, 2)), t0);
        game.update(Action::Enter(d(1)), t0); //1 nu are conflict

        assert!(!game.is_error(p(0, 2)));

        game.update(Action::ToggleCheckMode, t0);
        assert_eq!(game.check_mode(), CheckMode::Strict);
        assert!(game.is_error(p(0, 2)));
        assert!(!game.is_error(p(0, 0))); //celulele date nu sunt erori
    }

    #[test]
    fn pause_blocks_game() {
        let t0 = Instant::now();
        let mut game = sample_game(t0);

        game.update(Action::TogglePause, t0 + Duration::from_secs(10));
        assert_eq!(game.status(), Status::Paused);

        //ignorat cat timp e pe pauza
        game.update(Action::MoveTo(p(0, 2)), t0 + Duration::from_secs(15));
        game.update(Action::Enter(d(4)), t0 + Duration::from_secs(15));
        assert_eq!(game.board().get(p(0, 2)), Cell::Empty);

        game.update(Action::TogglePause, t0 + Duration::from_secs(60));
        assert_eq!(game.status(), Status::Playing);
        assert_eq!(
            game.elapsed(t0 + Duration::from_secs(70)),
            Duration::from_secs(20)
        );

        game.update(Action::MoveTo(p(0, 2)), t0 + Duration::from_secs(70));
        game.update(Action::Enter(d(4)), t0 + Duration::from_secs(70));
        assert_eq!(game.board().get(p(0, 2)), Cell::Filled(d(4)));
    }

    #[test]
    fn win_freezes_game() {
        let t0 = Instant::now();
        let mut game = sample_game(t0);
        let t_win = t0 + Duration::from_secs(42);

        solve_game(&mut game, t_win);
        assert_eq!(game.status(), Status::Won);
        assert_eq!(
            game.elapsed(t_win + Duration::from_secs(100)),
            Duration::from_secs(42)
        );

        //dupa victorie orice modificare e ignorata
        game.update(Action::MoveTo(p(0, 2)), t_win + Duration::from_secs(101));
        game.update(Action::Clear, t_win + Duration::from_secs(101));
        assert_eq!(game.board().get(p(0, 2)), Cell::Filled(d(4)));
    }
}
