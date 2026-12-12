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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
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
        [
            //tip si pozitie rand/col/careu
            Unit {
                kind: UnitKind::Row,
                index: self.row,
            },
            Unit {
                kind: UnitKind::Col,
                index: self.col,
            },
            Unit {
                kind: UnitKind::Box,
                index: self.box_index(),
            },
        ]
    }

    pub fn peers(self) -> impl Iterator<Item = Self> {
        //pozitille care impart row/col/careu cu pozitia data
        let row_peers = Unit {
            kind: UnitKind::Row,
            index: self.row,
        }
        .cells()
        .filter(move |&p| p.col != self.col);

        let col_peers = Unit {
            kind: UnitKind::Col,
            index: self.col,
        }
        .cells()
        .filter(move |&p| p.row != self.row);

        let box_peers = Unit {
            kind: UnitKind::Box,
            index: self.box_index(),
        }
        .cells()
        .filter(move |&p| p.row != self.row && p.col != self.col);

        row_peers.chain(col_peers).chain(box_peers)
    }

    pub fn all() -> impl Iterator<Item = Self> {
        //toate poz rand cu rand
        (0..9).flat_map(|row| (0..9).map(move |col| Self { row, col }))
    }

    #[must_use]
    pub fn step(self, dir: Direction) -> Self {
        //pozitia vecina cu wrap la margini
        let (row, col) = match dir {
            Direction::Up => ((self.row + 8) % 9, self.col),
            Direction::Down => ((self.row + 1) % 9, self.col),
            Direction::Left => (self.row, (self.col + 8) % 9),
            Direction::Right => (self.row, (self.col + 1) % 9),
        };
        Self { row, col }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DigitSet(u16); //1..=9 stocata pe biti in u16

impl DigitSet {
    pub const EMPTY: Self = Self(0);
    pub const ALL: Self = Self(0b11_1111_1110);

    //bitul este setat daca cifra e in multime

    fn bit(digit: Digit) -> u16 {
        1_u16 << digit.get()
    }

    #[must_use]
    pub fn contains(self, digit: Digit) -> bool {
        self.0 & Self::bit(digit) != 0
    }

    pub fn insert(&mut self, digit: Digit) {
        self.0 |= Self::bit(digit);
    }

    pub fn remove(&mut self, digit: Digit) {
        self.0 &= !Self::bit(digit);
    }

    #[must_use]
    pub fn len(self) -> u32 {
        self.0.count_ones()
    }

    #[must_use]
    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    #[must_use] //cifrele din oricare doua multimi
    pub fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    #[must_use]
    pub fn complement(self) -> Self {
        //nu sunt in multime
        Self(!self.0 & Self::ALL.0)
    }
}

#[derive(Debug, Clone)]
pub struct DigitSetIter(u16);

impl Iterator for DigitSetIter {
    type Item = Digit;

    fn next(&mut self) -> Option<Digit> {
        if self.0 == 0 {
            return None;
        }
        let tz = self.0.trailing_zeros();
        self.0 &= self.0 - 1;
        u8::try_from(tz).ok().and_then(Digit::new)
    }
}

impl IntoIterator for DigitSet {
    type Item = Digit;
    type IntoIter = DigitSetIter;

    fn into_iter(self) -> Self::IntoIter {
        DigitSetIter(self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UnitKind {
    Row,
    Col,
    Box,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Unit {
    //o unitate cu index, tip
    kind: UnitKind,
    index: u8,
}

impl Unit {
    #[must_use]
    pub fn new(kind: UnitKind, index: u8) -> Option<Self> {
        if index < 9 {
            Some(Self { kind, index })
        } else {
            None
        }
    }

    #[must_use]
    pub fn kind(self) -> UnitKind {
        self.kind
    }

    #[must_use]
    pub fn index(self) -> u8 {
        self.index
    }

    pub fn all() -> impl Iterator<Item = Self> {
        //pt unitati luate pe rand
        (0..9_u8)
            .map(|index| Self {
                kind: UnitKind::Row,
                index,
            }) //randuri
            .chain((0..9_u8).map(|index| Self {
                kind: UnitKind::Col,
                index,
            })) // apoi coloanele
            .chain((0..9_u8).map(|index| Self {
                kind: UnitKind::Box,
                index,
            })) // apoi careurile
    }

    pub fn cells(self) -> impl Iterator<Item = Pos> {
        (0..9_u8).map(move |i| match self.kind {
            //cele 9 pos din unitate
            UnitKind::Row => Pos {
                row: self.index,
                col: i,
            },
            UnitKind::Col => Pos {
                row: i,
                col: self.index,
            },
            UnitKind::Box => Pos {
                row: (self.index / 3) * 3 + (i / 3),
                col: (self.index % 3) * 3 + (i % 3),
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn u(kind: UnitKind, index: u8) -> Unit {
        Unit::new(kind, index).expect("unit valid")
    }

    fn d(value: u8) -> Digit {
        Digit::new(value).expect("cifra valida")
    }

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

        let box4: HashSet<Pos> = u(UnitKind::Box, 4).cells().collect();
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

    #[test]
    fn set_and_all_empty() {
        assert!(DigitSet::EMPTY.is_empty());
        assert_eq!(DigitSet::EMPTY.len(), 0);
        assert!(!DigitSet::ALL.is_empty());
        assert_eq!(DigitSet::ALL.len(), 9);
    }

    #[test]
    fn set_i_r_d() {
        let mut set = DigitSet::EMPTY;
        set.insert(d(4));
        assert!(set.contains(d(4)));
        assert_eq!(set.len(), 1);

        //cifra iar
        set.insert(d(4));
        assert_eq!(set.len(), 1);

        set.remove(d(4));
        assert!(!set.contains(d(4)));
        assert!(set.is_empty());
    }

    #[test]
    fn set_complementset_bits() {
        assert_eq!(DigitSet::ALL.complement(), DigitSet::EMPTY);
        assert_eq!(DigitSet::EMPTY.complement(), DigitSet::ALL);
        assert_eq!(DigitSet::EMPTY.complement().len(), 9);

        let mut partial = DigitSet::EMPTY;
        partial.insert(d(1));
        partial.insert(d(9));
        let comp = partial.complement();
        assert_eq!(comp.len(), 7);
        assert!(!comp.contains(d(1)));
        assert!(!comp.contains(d(9)));
        assert!(comp.contains(d(5)));
    }

    #[test]
    fn set_union() {
        let mut a = DigitSet::EMPTY;
        a.insert(d(2));
        a.insert(d(5));

        let mut b = DigitSet::EMPTY;
        b.insert(d(5));
        b.insert(d(9));

        let united = a.union(b);
        let digits: Vec<u8> = united.into_iter().map(Digit::get).collect();
        assert_eq!(digits, vec![2, 5, 9]);
    }

    #[test]
    fn set_asc_order() {
        let mut set = DigitSet::EMPTY;
        set.insert(d(9));
        set.insert(d(2));
        set.insert(d(5));

        let collected: Vec<u8> = set.into_iter().map(Digit::get).collect();
        assert_eq!(collected, vec![2, 5, 9]);

        let all_digits: Vec<u8> = DigitSet::ALL.into_iter().map(Digit::get).collect();
        assert_eq!(all_digits, (1..=9).collect::<Vec<u8>>());
    }

    #[test]
    fn step_movewrap_edges() {
        let top_left = Pos::new(0, 0).unwrap();
        assert_eq!(top_left.step(Direction::Up), Pos::new(8, 0).unwrap());
        assert_eq!(top_left.step(Direction::Left), Pos::new(0, 8).unwrap());
        assert_eq!(top_left.step(Direction::Down), Pos::new(1, 0).unwrap());
        assert_eq!(top_left.step(Direction::Right), Pos::new(0, 1).unwrap());

        let bottom_right = Pos::new(8, 8).unwrap();
        assert_eq!(bottom_right.step(Direction::Down), Pos::new(0, 8).unwrap());
        assert_eq!(bottom_right.step(Direction::Right), Pos::new(8, 0).unwrap());
    }

    #[test]
    fn return_to_start() {
        let start = Pos::new(3, 5).unwrap();
        for dir in [
            Direction::Up,
            Direction::Down,
            Direction::Left,
            Direction::Right,
        ] {
            let mut cur = start;
            for _ in 0..9 {
                cur = cur.step(dir);
            }
            assert_eq!(cur, start);
        }
    }
}
