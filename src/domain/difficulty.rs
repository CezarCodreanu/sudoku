use std::fmt;
use std::ops::RangeInclusive;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Difficulty {
    Easy,
    Medium,
    Hard,
}

impl Difficulty {
    pub const ALL: [Self; 3] = [Self::Easy, Self::Medium, Self::Hard]; //util pentru meniul jocului

    #[must_use]
    pub fn clue_range(self) -> RangeInclusive<usize> {
        match self {
            //nr de indicii per dificultate
            Self::Easy => 36..=40,
            Self::Medium => 30..=35,
            Self::Hard => 25..=29,
        }
    }
}

impl fmt::Display for Difficulty {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            Self::Easy => "Easy",
            Self::Medium => "Medium",
            Self::Hard => "Hard",
        };
        write!(f, "{label}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clue_ranges_are_ordered_and_disjoint() {
        let hard = Difficulty::Hard.clue_range();
        let medium = Difficulty::Medium.clue_range();
        let easy = Difficulty::Easy.clue_range();

        assert!(hard.end() < medium.start());
        assert!(medium.end() < easy.start());
    }

    #[test]
    fn display_formats_correctly() {
        assert_eq!(Difficulty::Easy.to_string(), "Easy");
        assert_eq!(Difficulty::Medium.to_string(), "Medium");
        assert_eq!(Difficulty::Hard.to_string(), "Hard");
    }
}
