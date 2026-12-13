use rand::seq::SliceRandom;
use rand::{Rng, RngExt};

use super::difficulty::Difficulty;
use super::grid::Grid;
use super::solver::{has_unique_solution, solve};
use super::types::{Digit, Pos, Unit, UnitKind};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Puzzle {
    //indiciile, sol si dificultatea pentru un puzzle generat
    givens: Grid, //solutie unica
    solution: Grid,
    difficulty: Difficulty,
}

impl Puzzle {
    #[must_use]
    pub fn from_givens(givens: Grid, difficulty: Difficulty) -> Option<Self> {
        if !has_unique_solution(&givens) {
            //grila nu are solutie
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

fn random_full_grid<R: Rng>(rng: &mut R) -> Grid {
    let mut grid = Grid::empty(); //grid complet random, valid
    let mut digits: [Digit; 9] =
        [1, 2, 3, 4, 5, 6, 7, 8, 9].map(|v| Digit::new(v).expect("cifrele 1..=9 sunt valide"));

    for box_idx in [0_u8, 4, 8] {
        digits.shuffle(rng); //umplem careurile independente din diagonala
        let unit = Unit::new(UnitKind::Box, box_idx).expect("0,4,8 valid");
        for (pos, &digit) in unit.cells().zip(digits.iter()) {
            grid.set(pos, Some(digit));
        }
    }

    solve(&grid) //rezolvam
        .expect("0,4,8 independente, exista solutie")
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

#[must_use]
pub fn generate<R: Rng>(difficulty: Difficulty, rng: &mut R) -> Puzzle {
    const MAX_ATTEMPTS: usize = 20;
    //puzzle generat cu dificultatea data si sol unica
    let range = difficulty.clue_range();
    let target = rng.random_range(range.clone());
    let mut best: Option<(Grid, Grid)> = None;

    for _ in 0..MAX_ATTEMPTS {
        let solution = random_full_grid(rng);
        let givens = remove_clues(&solution, target, rng);
        let clues = givens.filled_count();

        if range.contains(&clues) {
            return Puzzle {
                givens,
                solution,
                difficulty,
            };
        }

        let is_better = best
            .as_ref()
            .is_none_or(|(best_givens, _)| clues < best_givens.filled_count());
        if is_better {
            best = Some((givens, solution));
        }
    }
 
    let (givens, solution) = best.expect("MAX_ATTEMPTS > 0");
    Puzzle {
        givens,
        solution,
        difficulty,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::rules::is_solved;
    use rand::SeedableRng;
    use rand::rngs::StdRng;

    fn seeded_rng(seed: u64) -> StdRng {
        StdRng::seed_from_u64(seed)
    }

    #[test]
    fn fullgrid_validwith_seed() {
        let g1 = random_full_grid(&mut seeded_rng(1));
        let g2 = random_full_grid(&mut seeded_rng(2));

        assert!(is_solved(&g1));
        assert!(is_solved(&g2));
        assert_ne!(g1, g2);
    }

    #[test]
    fn deterministic_same_seed() {
        let p1 = generate(Difficulty::Medium, &mut seeded_rng(42));
        let p2 = generate(Difficulty::Medium, &mut seeded_rng(42));
        assert_eq!(p1, p2);
    }

    #[test]
    fn unique_sol_valid_clues() {
        for difficulty in Difficulty::ALL {
            let max_clues = *difficulty.clue_range().end();

            for seed in 0..5_u64 {
                let puzzle = generate(difficulty, &mut seeded_rng(seed));
                assert_eq!(puzzle.difficulty(), difficulty);
                assert!(has_unique_solution(puzzle.givens()));
                assert_eq!(solve(puzzle.givens()).as_ref(), Some(puzzle.solution()));
                assert!(puzzle.givens().filled_count() <= max_clues);

                for pos in Pos::all() {
                    if let Some(clue) = puzzle.givens().get(pos) {
                        assert_eq!(puzzle.solution().get(pos), Some(clue));
                    }
                }
            }
        }
    }

    #[test]
    fn puzzle_from_givens_validates_uniqueness() {
        let valid_str =
            "53..7....6..195....98....6.8...6...34..8.3..17...2...6.6....28....419..5....8..79";
        let valid_grid: Grid = valid_str.parse().unwrap();
        let puzzle = Puzzle::from_givens(valid_grid.clone(), Difficulty::Medium)
            .expect("puzzle cu sol unica");
        assert_eq!(puzzle.givens(), &valid_grid);
        assert_eq!(puzzle.difficulty(), Difficulty::Medium);

        assert_eq!(Puzzle::from_givens(Grid::empty(), Difficulty::Easy), None); //grila goala cu sol multiple

        let mut conflicting = Grid::empty(); //cu conflict
        conflicting.set(Pos::new(0, 0).unwrap(), Digit::new(5));
        conflicting.set(Pos::new(0, 1).unwrap(), Digit::new(5));
        assert_eq!(Puzzle::from_givens(conflicting, Difficulty::Easy), None);
    }
}
