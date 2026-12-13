use sudoku::tui::{self, app::App};

fn main() -> anyhow::Result<()> {
    let app = App::new(rand::rng());

    let mut terminal = ratatui::init();
    let result = tui::run(&mut terminal, app);
    ratatui::restore();
    result
}
