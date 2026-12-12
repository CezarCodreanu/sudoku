use super::grid::Grid;
use super::types::{Digit, DigitSet, Pos};

struct Solver {
    //starea solverului
    grid: Grid,
    rows: [DigitSet; 9],
    cols: [DigitSet; 9],
    boxes: [DigitSet; 9],
}

impl Solver {
    fn new(grid: &Grid) -> Option<Self> {
        //construieste solverul
        let mut rows = [DigitSet::EMPTY; 9]; //goale
        let mut cols = [DigitSet::EMPTY; 9];
        let mut boxes = [DigitSet::EMPTY; 9];

        for pos in Pos::all() {
            if let Some(digit) = grid.get(pos) {
                let r = usize::from(pos.row());
                let c = usize::from(pos.col());
                let b = usize::from(pos.box_index());

                if rows[r].contains(digit) || cols[c].contains(digit) || boxes[b].contains(digit) {
                    return None; //daca exista conflicte
                }

                rows[r].insert(digit);
                cols[c].insert(digit);
                boxes[b].insert(digit);
            }
        }

        Some(Self {
            grid: grid.clone(),
            rows,
            cols,
            boxes,
        })
    }

    fn candidates(&self, pos: Pos) -> DigitSet {
        //cifrele de pe pos
        let r = usize::from(pos.row());
        let c = usize::from(pos.col());
        let b = usize::from(pos.box_index());

        self.rows[r]
            .union(self.cols[c])
            .union(self.boxes[b])
            .complement()
    }

    fn place(&mut self, pos: Pos, digit: Digit) {
        //actualizeaza dupa ce pune cifra
        self.grid.set(pos, Some(digit));
        self.rows[usize::from(pos.row())].insert(digit);
        self.cols[usize::from(pos.col())].insert(digit);
        self.boxes[usize::from(pos.box_index())].insert(digit);
    }

    fn remove(&mut self, pos: Pos, digit: Digit) {
        self.grid.set(pos, None);
        self.rows[usize::from(pos.row())].remove(digit);
        self.cols[usize::from(pos.col())].remove(digit);
        self.boxes[usize::from(pos.box_index())].remove(digit);
    }

    fn best_empty_cell(&self) -> Option<(Pos, DigitSet)> {
        //
        Pos::all()
            .filter(|&pos| self.grid.get(pos).is_none())
            .map(|pos| (pos, self.candidates(pos)))
            .min_by_key(|&(_, candidates)| candidates.len())
    }

    fn search(&mut self, limit: usize, solutions: &mut Vec<Grid>) {
        //backtrack pt solutiile gasite
        if solutions.len() >= limit {
            return;
        }
        //daca atinge limita impusa, ne oprim
        let Some((pos, candidates)) = self.best_empty_cell() else {
            solutions.push(self.grid.clone());
            return;
        };

        for digit in candidates {
            self.place(pos, digit);
            self.search(limit, solutions);
            self.remove(pos, digit);

            if solutions.len() >= limit {
                return;
            }
        }
    }
}

#[must_use]
pub fn solve(grid: &Grid) -> Option<Grid> {
    //returneaza none daca nu exista solutie
    let mut solver = Solver::new(grid)?;
    let mut solutions = Vec::with_capacity(1);
    solver.search(1, &mut solutions);
    solutions.into_iter().next()
}

#[must_use]
pub fn count_solutions(grid: &Grid, limit: usize) -> usize {
    let Some(mut solver) = Solver::new(grid) else {
        return 0;
    }; //ne oprim la limit
    let mut solutions = Vec::with_capacity(limit.min(2));
    solver.search(limit, &mut solutions);
    solutions.len()
}

#[must_use]
pub fn has_unique_solution(grid: &Grid) -> bool {
    count_solutions(grid, 2) == 1 //o singura sol
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::rules::is_solved;

    const PUZZLE: &str =
        "53..7....6..195....98....6.8...6...34..8.3..17...2...6.6....28....419..5....8..79";

    const SOLUTION: &str = "\
        534678912\
        672195348\
        198342567\
        859761423\
        426853791\
        713924856\
        961537284\
        287419635\
        345286179";

    const HARD: &str =
        "8..........36......7..9.2...5...7.......457.....1...3...1....68..85...1..9....4..";

    fn p(row: u8, col: u8) -> Pos {
        Pos::new(row, col).expect("poz valida")
    }

    fn d(value: u8) -> Digit {
        Digit::new(value).expect("cifra valida")
    }

    #[test]
    fn solve_exact_solution() {
        let puzzle: Grid = PUZZLE.parse().unwrap();
        let expected: Grid = SOLUTION.parse().unwrap();
        assert_eq!(solve(&puzzle), Some(expected));
    }

    #[test]
    fn solve_hard_puzzle_valid() {
        let hard: Grid = HARD.parse().unwrap();
        let solved = solve(&hard).expect("varianta dificila rezolvata");

        assert!(is_solved(&solved));
        for pos in Pos::all() {
            if let Some(clue) = hard.get(pos) {
                assert_eq!(solved.get(pos), Some(clue));
            }
        }
    }

    #[test]
    fn empty_grid_valid() {
        let empty = Grid::empty();
        let solved = solve(&empty).expect("grila goala are solutie");
        assert!(is_solved(&solved));
    }

    #[test]
    fn unique_sol_valid_puzzle() {
        let puzzle: Grid = PUZZLE.parse().unwrap();
        assert_eq!(count_solutions(&puzzle, 2), 1);
        assert!(has_unique_solution(&puzzle));
    }

    #[test]
    fn count_sol_empty_grid() {
        let empty = Grid::empty();
        assert_eq!(count_solutions(&empty, 2), 2);
        assert!(!has_unique_solution(&empty));
    }

    #[test]
    fn grid_zero_solutions() {
        let mut grid = Grid::empty();
        grid.set(p(0, 0), Some(d(5)));
        grid.set(p(0, 5), Some(d(5)));

        assert_eq!(solve(&grid), None);
        assert_eq!(count_solutions(&grid, 2), 0);
    }

    #[test]
    fn unsolvable_grid_bad() {
        let mut grid = Grid::empty();

        for col in 0..8_u8 {
            grid.set(p(0, col), Some(d(col + 1)));
        }
        grid.set(p(1, 8), Some(d(9)));

        assert_eq!(solve(&grid), None);
        assert_eq!(count_solutions(&grid, 2), 0);
    }

    #[test]
    fn solved_grid_onesolution() {
        let solution: Grid = SOLUTION.parse().unwrap();
        assert_eq!(count_solutions(&solution, 2), 1);
        assert!(has_unique_solution(&solution));
    }

    #[test]
    fn count_sol_nopanic() {
        let solution: Grid = SOLUTION.parse().unwrap();
        assert_eq!(count_solutions(&solution, usize::MAX), 1);
    }

}
