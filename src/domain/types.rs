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

    #[must_use]
    pub fn units(self) -> [Unit; 3] {
        //pozitia(rand, col, careul)
        [
            Unit::Row(self.row),
            Unit::Col(self.col),
            Unit::Box(self.box_index()),
        ]
    }

    pub fn peers(self) -> impl Iterator<Item = Self> {
        //pozitille care impart row/col/careu cu pozitia data
        let row_peers = Unit::Row(self.row)
            .cells()
            .filter(move |&p| p.col != self.col);
        let col_peers = Unit::Col(self.col)
            .cells()
            .filter(move |&p| p.row != self.row);
        let box_peers = Unit::Box(self.box_index())
            .cells()
            .filter(move |&p| p.row != self.row && p.col != self.col);

        row_peers.chain(col_peers).chain(box_peers)
    }

    pub fn all() -> impl Iterator<Item = Self> {
        (0..9).flat_map(|row| (0..9).map(move |col| Self { row, col }))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Unit {
    //unitatile tabelei(27) cu index 0~8
    Row(u8),
    Col(u8),
    Box(u8),
}

impl Unit {
    pub fn all() -> impl Iterator<Item = Self> {
        (0..9_u8)
            .map(Self::Row) //intai randurile
            .chain((0..9_u8).map(Self::Col)) //urm coloanele
            .chain((0..9_u8).map(Self::Box)) //careul in care se afla unitatea
    }

    pub fn cells(self) -> impl Iterator<Item = Pos> {
        //pozitiile din unitate
        (0..9_u8).map(move |i| match self {
            Self::Row(r) => Pos { row: r, col: i },
            Self::Col(c) => Pos { row: i, col: c },
            Self::Box(b) => Pos {
                row: (b / 3) * 3 + (i / 3),
                col: (b % 3) * 3 + (i % 3),
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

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

    #[test]
    fn cells_valid() {
        assert_eq!(Unit::all().count(), 27);

        for unit in Unit::all() {
            let unique: HashSet<Pos> = unit.cells().collect();
            assert_eq!(unique.len(), 9);
        }

        let box4: HashSet<Pos> = Unit::Box(4).cells().collect();
        assert!(box4.contains(&Pos::new(3, 3).unwrap()));
        assert!(box4.contains(&Pos::new(4, 4).unwrap()));
        assert!(box4.contains(&Pos::new(5, 5).unwrap()));
        assert!(!box4.contains(&Pos::new(2, 2).unwrap()));
        assert!(!box4.contains(&Pos::new(6, 6).unwrap()));
    }

    #[test]
    fn units_consistency() {
        for pos in Pos::all() {
            for unit in pos.units() {
                assert!(unit.cells().any(|cell| cell == pos));
            }
            let appearances = Unit::all()
                .filter(|unit| unit.cells().any(|cell| cell == pos))
                .count();
            assert_eq!(appearances, 3);
        }
    }

    #[test]
    fn unique_symmetric() {
        for a in Pos::all() {
            let peers: Vec<Pos> = a.peers().collect();
            assert_eq!(peers.len(), 20);
            assert!(!peers.contains(&a));

            let unique: HashSet<Pos> = peers.iter().copied().collect();
            assert_eq!(unique.len(), 20);

            for b in peers {
                assert!(b.peers().any(|p| p == a));
            }
        }
    }
}
