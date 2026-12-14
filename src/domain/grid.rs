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
