#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Digit(u8);

impl Digit {
    #[must_use]
    pub fn new(value: u8) -> Option<Self> {
        if (1..=9).contains(&value) {
            Some(Self(value))
        } else {
            None
        }
    }

    #[must_use]
    pub fn get(self) -> u8 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Pos {
    row: u8,
    col: u8,
}

impl Pos {
    #[must_use]
    pub fn new(row: u8, col: u8) -> Option<Self> {
        if row < 9 && col < 9 {
            Some(Self { row, col })
        } else {
            None
        }
    }
    #[must_use]
    pub fn row(self) -> u8 {
        self.row
    }

    #[must_use]
    pub fn col(self) -> u8 {
        self.col
    }

    #[must_use]
    pub fn index(self) -> usize {
        //indexul linier rand cu rand
        usize::from(self.row) * 9 + usize::from(self.col)
    }

    #[must_use]
    pub fn box_index(self) -> u8 {
        //indexul careului 0 .. 8
        (self.row / 3) * 3 + (self.col / 3)
    }

    pub fn all() -> impl Iterator<Item = Self> {
        (0..9).flat_map(|row| (0..9).map(move |col| Self { row, col }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_not_valid() {
        assert_eq!(Digit::new(0), None);
    }

    #[test]
    fn ten_not_valid() {
        assert_eq!(Digit::new(10), None);
    }

    #[test]
    fn valid_numbers() {
        for val in 1..=9 {
            let digit = Digit::new(val);
            assert_eq!(digit.map(Digit::get), Some(val));
        }
    }

    #[test]
    fn outside_position_none() {
        assert_eq!(Pos::new(9, 0), None);
        assert_eq!(Pos::new(0, 9), None);
    }

    #[test]
    fn box_index_ok() {
        assert_eq!(Pos::new(0, 0).unwrap().box_index(), 0);
        assert_eq!(Pos::new(2, 6).unwrap().box_index(), 2);
        assert_eq!(Pos::new(4, 4).unwrap().box_index(), 4);
        assert_eq!(Pos::new(5, 1).unwrap().box_index(), 3);
        assert_eq!(Pos::new(8, 8).unwrap().box_index(), 8);
    }

    #[test]
    fn index_ok() {
        assert_eq!(Pos::new(0, 0).unwrap().index(), 0);
        assert_eq!(Pos::new(0, 8).unwrap().index(), 8);
        assert_eq!(Pos::new(1, 0).unwrap().index(), 9);
        assert_eq!(Pos::new(8, 8).unwrap().index(), 80);
    }

    #[test]
    fn all_ok() {
        assert_eq!(Pos::all().count(), 81);

        for (expected_idx, pos) in Pos::all().enumerate() {
            assert_eq!(pos.index(), expected_idx);
        }
    }

    #[test]
    fn nine_positions_ok() {
        for box_id in 0..9 {
            let count = Pos::all().filter(|p| p.box_index() == box_id).count();
            assert_eq!(count, 9);
        }
    }
}
