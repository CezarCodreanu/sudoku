use super::grid::Grid;
use super::types::{Digit, Pos, Unit};
use std::collections::HashSet;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Conflicts {
    positions: HashSet<Pos>, //poz cu conflict
}

impl Conflicts {
    #[must_use]
    pub fn contains(&self, pos: Pos) -> bool {
        self.positions.contains(&pos)
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.positions.is_empty()
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.positions.len()
    }
}

#[must_use]
pub fn find_conflicts(grid: &Grid) -> Conflicts {
    let mut positions = HashSet::new();

    for unit in Unit::all() {
        let mut seen: [Vec<Pos>; 9] = Default::default();
        for pos in unit.cells() {
            if let Some(digit) = grid.get(pos) {
                let idx = usize::from(digit.get() - 1);
                seen[idx].push(pos); //retin poz cifrei din unitate
            }
        }
        for group in seen {
            if group.len() >= 2 {
                positions.extend(group);
            }
        }
    }

    Conflicts { positions }
}

#[must_use]
pub fn can_place(grid: &Grid, pos: Pos, digit: Digit) -> bool {
    pos.peers().all(|peer| grid.get(peer) != Some(digit))
} //digit bun pe poz in functie de vecini

#[must_use]
pub fn is_solved(grid: &Grid) -> bool {
    grid.is_full() && find_conflicts(grid).is_empty() //grila completa si fara conflict
}

#[cfg(test)]
mod tests {
    use super::*;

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

    fn p(row: u8, col: u8) -> Pos {
        Pos::new(row, col).expect("pozitie valida")
    }

    fn d(value: u8) -> Digit {
        Digit::new(value).expect("cifra valida")
    }

    #[test]
    fn empty_grid_valid() {
        let empty = Grid::empty();
        assert!(find_conflicts(&empty).is_empty());
        assert!(!is_solved(&empty));

        let puzzle: Grid = PUZZLE.parse().unwrap();
        assert!(find_conflicts(&puzzle).is_empty());
        assert!(!is_solved(&puzzle));

        let solution: Grid = SOLUTION.parse().unwrap();
        assert!(find_conflicts(&solution).is_empty());
        assert!(is_solved(&solution));
    }

    #[test]
    fn conflict_detect() {
        let mut g_row = Grid::empty(); //pe rand
        g_row.set(p(0, 0), Some(d(5)));
        g_row.set(p(0, 7), Some(d(5)));
        let c_row = find_conflicts(&g_row);
        assert_eq!(c_row.len(), 2);
        assert!(c_row.contains(p(0, 0)));
        assert!(c_row.contains(p(0, 7)));

        let mut g_col = Grid::empty();
        g_col.set(p(1, 2), Some(d(8)));
        g_col.set(p(8, 2), Some(d(8)));
        let c_col = find_conflicts(&g_col); //pe coloana
        assert_eq!(c_col.len(), 2);
        assert!(c_col.contains(p(1, 2)));
        assert!(c_col.contains(p(8, 2)));

        let mut g_box = Grid::empty();
        g_box.set(p(0, 0), Some(d(3)));
        g_box.set(p(1, 1), Some(d(3)));
        let c_box = find_conflicts(&g_box); //in careu(r/c diferite)
        assert_eq!(c_box.len(), 2);
        assert!(c_box.contains(p(0, 0)));
        assert!(c_box.contains(p(1, 1)));
    }

    #[test]
    fn same_digit_in_different_units_is_valid() {
        let mut grid = Grid::empty();
        grid.set(p(0, 0), Some(d(5)));
        grid.set(p(4, 4), Some(d(5)));
        assert!(find_conflicts(&grid).is_empty());
    }

    #[test]
    fn identic_digit_marked() {
        let mut grid = Grid::empty();
        //3 cifre identice cu suprapunere la (0,0)
        grid.set(p(0, 0), Some(d(5)));
        grid.set(p(0, 4), Some(d(5)));
        grid.set(p(0, 8), Some(d(5)));
        grid.set(p(5, 0), Some(d(5)));

        let conflicts = find_conflicts(&grid);
        assert_eq!(conflicts.len(), 4);
        assert!(conflicts.contains(p(0, 0)));
        assert!(conflicts.contains(p(0, 4)));
        assert!(conflicts.contains(p(0, 8)));
        assert!(conflicts.contains(p(5, 0)));
    }

    #[test]
    fn broken_sol_unsolved() {
        let mut broken: Grid = SOLUTION.parse().unwrap();
        let a = broken.get(p(0, 0));
        let b = broken.get(p(0, 4));
        broken.set(p(0, 0), b);
        broken.set(p(0, 4), a);

        assert!(broken.is_full());
        assert!(!is_solved(&broken));
    }

    #[test]
    fn checks_peers() {
        let puzzle: Grid = PUZZLE.parse().unwrap();
        assert!(!can_place(&puzzle, p(0, 2), d(5))); //pe 0 este deja un 5 la 0,0
        assert!(can_place(&puzzle, p(0, 2), d(4)));
    }
}
