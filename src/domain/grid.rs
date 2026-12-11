use std::fmt;
use std::ops::Index;
use std::str::FromStr;

use super::types::{Digit, Pos};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grid {
    cells: [Option<Digit>; 81],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseGridError {
    WrongLength(usize),
    InvalidChar(char),
}

impl fmt::Display for ParseGridError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WrongLength(n) => write!(f, "grila are {n} de celule, trebuie 81"),
            Self::InvalidChar(c) => write!(f, "caracter invalid in grila: '{c}'"),
        }
    }
}

impl std::error::Error for ParseGridError {}

impl Grid {
    #[must_use]
    pub fn empty() -> Self {
        Self { cells: [None; 81] }
    }

    #[must_use]
    pub fn get(&self, pos: Pos) -> Option<Digit> {
        self.cells[pos.index()]
    }

    pub fn set(&mut self, pos: Pos, value: Option<Digit>) {
        self.cells[pos.index()] = value;
    }

    #[must_use]
    pub fn is_full(&self) -> bool {
        self.cells.iter().all(Option::is_some)
    }

    #[must_use]
    pub fn filled_count(&self) -> usize {
        self.cells.iter().filter(|cell| cell.is_some()).count()
    }
}

impl Index<Pos> for Grid {
    type Output = Option<Digit>;

    fn index(&self, pos: Pos) -> &Self::Output {
        &self.cells[pos.index()]
    }
}

impl FromStr for Grid {
    type Err = ParseGridError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let useful: Vec<char> = s
            .chars()
            .filter(|&c| !c.is_whitespace() && !matches!(c, '|' | '-' | '+'))
            .collect();

        if useful.len() != 81 {
            return Err(ParseGridError::WrongLength(useful.len()));
        }

        let mut cells = [None; 81];
        for (idx, ch) in useful.into_iter().enumerate() {
            cells[idx] = match ch {
                '.' | '0' => None,
                c => Some(
                    c.to_digit(10)
                        .and_then(|v| u8::try_from(v).ok())
                        .and_then(Digit::new)
                        .ok_or(ParseGridError::InvalidChar(c))?,
                ),
            };
        }

        Ok(Self { cells })
    }
}

impl fmt::Display for Grid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (row, cells) in self.cells.chunks(9).enumerate() {
            if row > 0 && row % 3 == 0 {
                writeln!(f, "------+-------+------")?;
            }
            for (col, cell) in cells.iter().enumerate() {
                if col > 0 && col % 3 == 0 {
                    write!(f, "| ")?;
                }
                match cell {
                    Some(digit) => write!(f, "{}", digit.get())?,
                    None => write!(f, ".")?,
                }
                if col < 8 {
                    write!(f, " ")?;
                }
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PUZZLE: &str =
        "53..7....6..195....98....6.8...6...34..8.3..17...2...6.6....28....419..5....8..79";

    #[test]
    fn empty_grid() {
        let grid = Grid::empty();
        assert_eq!(grid.filled_count(), 0);
        assert!(!grid.is_full());
    }

    #[test]
    fn set_get_ok() {
        let mut grid = Grid::empty();
        let pos = Pos::new(3, 4).unwrap();
        let digit = Digit::new(9).unwrap();

        grid.set(pos, Some(digit));
        assert_eq!(grid.get(pos), Some(digit));
        assert_eq!(grid[pos], Some(digit)); //test index de pos

        grid.set(pos, None);
        assert_eq!(grid.get(pos), None);
    }

    #[test]
    fn puzzle_clues_ok() {
        let grid: Grid = PUZZLE.parse().unwrap();
        assert_eq!(grid.filled_count(), 30);
        assert!(!grid.is_full());
    }

    #[test]
    fn bad_length() {
        let short = ".".repeat(80);
        assert_eq!(short.parse::<Grid>(), Err(ParseGridError::WrongLength(80)));
    }

    #[test]
    fn invalid_char() {
        let invalid = format!("{}x", ".".repeat(80));
        assert_eq!(
            invalid.parse::<Grid>(),
            Err(ParseGridError::InvalidChar('x'))
        );
    }

    #[test]
    fn display_parse() {
        let original: Grid = PUZZLE.parse().unwrap();
        let rendered = original.to_string();
        let reparsed: Grid = rendered.parse().unwrap();
        assert_eq!(reparsed, original);
    }
}
