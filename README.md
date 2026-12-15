# Terminal Sudoku

A 9x9 Sudoku game that runs in the terminal, written in Rust. Every game starts with a freshly generated puzzle that has exactly one solution.

Project for assignment 15 (Sudoku).

<p align="center">
  <img src="ss/menu.png" alt="Menu" width="400">
  <br>
  <img src="ss/game.png" alt="Game" width="400">
</p>

## Features

- 3 difficulty levels: Easy (36–40 clues), Medium (30–35), Hard (25–29)
- a new puzzle every game, always with a unique solution
- keyboard navigation (arrow keys or WASD)
- mistakes are shown in red as soon as you enter a digit
- two check modes: **Conflicts** (repeated digits in a row, column or box) and **Strict** (any digit that differs from the solution)
- a timer that stops when you finish

## Running

Requires Rust 1.88 or newer (the project uses the 2024 edition).

```bash
git clone https://github.com/CezarCodreanu/sudoku.git
cd sudoku
cargo run --release
```

The terminal needs to be at least 44x17 characters.

## Controls

**Menu:** `↑` / `↓` pick a difficulty, `Enter` starts, `1` / `2` / `3` start Easy / Medium / Hard directly, `q` quits.

**Game:**

| Key | Action |
| --- | --- |
| arrows / `WASD` | move the cursor |
| `1`–`9` | enter a digit |
| `0`, `.`, `Backspace`, `Delete` | clear the cell |
| `m` | switch check mode |
| `n` / `Esc` | back to the menu |
| `q` / `Ctrl+C` | quit |

On the board, the cursor's row, column and box are gray, cells with the same digit as the cursor are blue, and mistakes are red.

## Structure

```
src/
├── main.rs            starts the terminal and the game
├── lib.rs
├── domain/            Sudoku rules, no UI
│   ├── types.rs       Digit, Pos, Unit, DigitSet
│   ├── grid.rs        the 9x9 grid
│   ├── rules.rs       conflicts and solution check
│   ├── solver.rs      backtracking
│   ├── difficulty.rs  Easy / Medium / Hard
│   └── generator.rs   puzzle generation
├── game/              state of a single game
│   ├── action.rs
│   ├── board.rs
│   ├── state.rs
│   └── timer.rs
└── tui/               terminal interface
    ├── mod.rs         main loop
    ├── app.rs         menu / game
    ├── input.rs       keys -> commands
    ├── render.rs      drawing the screen
    ├── theme.rs       colors
    └── format.rs      time formatting
```

`tui` uses `game`, and `game` uses `domain`. Never the other way around.

## How a puzzle is generated

1. The three diagonal boxes are filled randomly (they share no rows or columns), then the solver fills in the rest of the grid.
2. Digits are removed in random order. After each removal, the solver checks that the solution is still unique. If it isn't, the digit goes back.
3. If the clue count doesn't land in the difficulty's range, it tries again, up to 20 times.

The solver is a backtracking search that always picks the cell with the fewest options. The digits used in each row, column and box are stored as bitmasks. To check uniqueness, it stops as soon as it finds a second solution.

## Dependencies

- [ratatui](https://ratatui.rs): terminal interface
- [rand](https://crates.io/crates/rand): randomness
- [anyhow](https://crates.io/crates/anyhow): error handling in `main`
