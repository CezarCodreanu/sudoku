use rand::seq::SliceRandom;
use rand::{Rng, RngExt};

use super::difficulty::Difficulty;
use super::grid::Grid;
use super::solver::{has_unique_solution, solve};
use super::types::{Digit, Pos, Unit};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Puzzle {
    //indiciile, sol si dificultatea pentru un puzzle generat
    givens: Grid, //indiciile
    solution: Grid,
    difficulty: Difficulty,
}

impl Puzzle {
    #[must_use]
    pub fn from_givens(givens: Grid, difficulty: Difficulty) -> Option<Self> {
        if !has_unique_solution(&givens) {
            //grila nu are solutie unica
            return None;
        }
        let solution = solve(&givens)?; //puzzle dintr un grid dat
        Some(Self {
            givens,
            solution,
            difficulty,
        })
    }

    #[must_use]
    pub fn givens(&self) -> &Grid {
        &self.givens
    }

    #[must_use]
    pub fn solution(&self) -> &Grid {
        &self.solution
    }

    #[must_use]
    pub fn difficulty(&self) -> Difficulty {
        self.difficulty
    }
}

fn random_full_grid<R: Rng>(rng: &mut R) -> Option<Grid> {
    let mut grid = Grid::empty();
    let mut digits = Digit::ALL;

    for unit in Unit::DIAGONAL_BOXES {
        digits.shuffle(rng); //casetele de pe diagonala nu au randuri/coloane comune
        for (pos, &digit) in unit.cells().zip(digits.iter()) {
            grid.set(pos, Some(digit));
        }
    }

    solve(&grid)
}

fn remove_clues<R: Rng>(solution: &Grid, target: usize, rng: &mut R) -> Grid {
    //scot celule din solutie
    let mut puzzle = solution.clone();
    let mut positions: Vec<Pos> = Pos::all().collect();
    positions.shuffle(rng);
    //pana la un nr de pozitii, targetul
    for pos in positions {
        if puzzle.filled_count() <= target {
            break;
        }

        let saved = puzzle.get(pos);
        puzzle.set(pos, None);

        if !has_unique_solution(&puzzle) {
            puzzle.set(pos, saved);
        }
    }

    puzzle
}

/// genereaza un puzzle cu solutie unica pentru dificultatea data
#[must_use]
pub fn generate<R: Rng>(difficulty: Difficulty, rng: &mut R) -> Option<Puzzle> {
    const MAX_ATTEMPTS: usize = 20;
    //puzzle generat cu dificultatea data si sol unica
    let range = difficulty.clue_range();
    let target = rng.random_range(range.clone());
    let mut best: Option<(Grid, Grid)> = None;

    for _ in 0..MAX_ATTEMPTS {
        let Some(solution) = random_full_grid(rng) else {
            continue;
        };
        let givens = remove_clues(&solution, target, rng);
        let clues = givens.filled_count();

        if range.contains(&clues) {
            return Some(Puzzle {
                givens,
                solution,
                difficulty,
            });
        }

        let is_better = best
            .as_ref()
            .is_none_or(|(best_givens, _)| clues < best_givens.filled_count());
        if is_better {
            best = Some((givens, solution));
        }
    }

    best.map(|(givens, solution)| Puzzle {
        givens,
        solution,
        difficulty,
    })
}