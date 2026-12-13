use std::time::Instant;
use sudoku::domain::difficulty::Difficulty;
use sudoku::domain::generator::generate;
use sudoku::game::state::Game;
use sudoku::tui::{self, app::App};

fn main() -> anyhow::Result<()> {
    let mut rng = rand::rng();
    let puzzle = generate(Difficulty::Medium, &mut rng);
    let app = App::new(Game::new(puzzle, Instant::now()));

    let mut terminal = ratatui::init();
    let result = tui::run(&mut terminal, app);
    ratatui::restore();
    result
}
