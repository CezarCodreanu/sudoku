#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Digit(u8);

impl Digit {

    pub const ALL: [Self; 9] = [
        Self(1), Self(2), Self(3), Self(4), Self(5),
        Self(6), Self(7), Self(8), Self(9),
    ];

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
    pub const TOP_LEFT: Self = Self { row: 0, col: 0 };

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

    pub const DIAGONAL_BOXES: [Self; 3] = [
        Self { kind: UnitKind::Box, index: 0 },
        Self { kind: UnitKind::Box, index: 4 },
        Self { kind: UnitKind::Box, index: 8 },
    ];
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
