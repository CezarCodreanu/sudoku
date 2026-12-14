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
