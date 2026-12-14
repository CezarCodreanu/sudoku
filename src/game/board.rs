use std::fmt;

use crate::domain::grid::Grid;
use crate::domain::types::{Digit, Pos};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cell {
    Empty,
    Given(Digit),
    Filled(Digit),
}

impl Cell {
    #[must_use]
    pub fn value(self) -> Option<Digit> {
        //cifra din celula/ indiferent de stare
        match self {
            Self::Empty => None,
            Self::Given(d) | Self::Filled(d) => Some(d),
        }
    }

    #[must_use]
    pub fn is_given(self) -> bool {
        matches!(self, Self::Given(_))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CellLocked; //modificarea unei celule date

impl fmt::Display for CellLocked {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "celula nu poate fi modificata")
    }
}

impl std::error::Error for CellLocked {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Board {
    cells: [Cell; 81],
}

impl Board {
    #[must_use] //tabla de start
    pub fn from_givens(givens: &Grid) -> Self {
        let mut cells = [Cell::Empty; 81];
        for pos in Pos::all() {
            if let Some(digit) = givens.get(pos) {
                cells[pos.index()] = Cell::Given(digit);
            }
        }
        Self { cells }
    }

    #[must_use]
    pub fn get(&self, pos: Pos) -> Cell {
        self.cells[pos.index()]
    }

    /// pune/sterge o cifra a jucatorului.
    ///
    /// # Errors
    ///
    /// returneaza `CellLocked` daca celula e data din puzzle.
    pub fn set_entry(&mut self, pos: Pos, value: Option<Digit>) -> Result<(), CellLocked> {
        let idx = pos.index(); //pune/sterge o cifra a jucatorului
        if self.cells[idx].is_given() {
            return Err(CellLocked); //eroare
        }
        self.cells[idx] = match value {
            Some(digit) => Cell::Filled(digit),
            None => Cell::Empty,
        };
        Ok(())
    }

    #[must_use]
    pub fn to_grid(&self) -> Grid {
        //pt conflicte si careu facut
        let mut grid = Grid::empty();
        for pos in Pos::all() {
            grid.set(pos, self.get(pos).value());
        }
        grid
    }
}
