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
        // - - 3 
        // 4 5 6
        // 7 8 9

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
