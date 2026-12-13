use crate::domain::types::{Digit, Direction, Pos};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Move(Direction),
    MoveTo(Pos),
    Enter(Digit),
    Clear,
    TogglePause,
    ToggleCheckMode,
}
