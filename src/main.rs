use sudoku::domain::difficulty::Difficulty;
use sudoku::domain::generator::generate;

fn main() {
    let mut rng = rand::rng();

    for difficulty in Difficulty::ALL {
        let puzzle = generate(difficulty, &mut rng);
        println!("{difficulty} ({} indicii):", puzzle.givens().filled_count());
        println!("{}", puzzle.givens());
    }
}
