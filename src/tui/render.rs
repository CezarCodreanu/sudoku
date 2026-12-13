use super::app::App;
use super::format::format_duration;
use super::theme;
use crate::domain::types::Pos;
use crate::game::board::Cell;
use crate::game::state::{CheckMode, Game};
use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Flex, Layout, Rect};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use std::time::Instant;

const BOARD_WIDTH: u16 = 31;
const BOARD_HEIGHT: u16 = 13;
const AREA_WIDTH: u16 = 44;
const AREA_HEIGHT: u16 = BOARD_HEIGHT + 4; //tabla + rand gol + status + 2 randuri ajutor

fn cell_style(game: &Game, pos: Pos) -> Style {
    let cursor = game.cursor();
    let cell = game.board().get(pos);
    let cursor_digit = game.board().get(cursor).value();

    let mut style = Style::default();

    let is_peer = pos.row() == cursor.row()//1. fundalul: vecin al cursorului sau aceeasi cifra
        || pos.col() == cursor.col()
        || pos.box_index() == cursor.box_index();
    if is_peer {
        style = style.patch(theme::PEER);
    }
    if let (Some(d), Some(cd)) = (cell.value(), cursor_digit)
        && d == cd
    {
        style = style.patch(theme::SAME_DIGIT);
    }

    match cell {
        //2. textul: data / completata
        Cell::Given(_) => style = style.patch(theme::GIVEN),
        Cell::Filled(_) => style = style.patch(theme::FILLED),
        Cell::Empty => {}
    }

    //3. eroarea suprascrie culoarea textului
    if game.is_error(pos) {
        style = style.patch(theme::ERROR);
    }

    //4. cursorul inverseaza totul la final
    if pos == cursor {
        style = style.patch(theme::CURSOR);
    }

    style
}

fn board_lines(game: &Game) -> Vec<Line<'static>> {
    let mut lines = Vec::with_capacity(usize::from(BOARD_HEIGHT));
    lines.push(Line::styled(
        "┌─────────┬─────────┬─────────┐",
        theme::BORDER,
    ));

    for row in 0..9_u8 {
        if row > 0 && row % 3 == 0 {
            lines.push(Line::styled(
                "├─────────┼─────────┼─────────┤",
                theme::BORDER,
            ));
        }

        let mut spans = Vec::with_capacity(13);
        for col in 0..9_u8 {
            if col % 3 == 0 {
                spans.push(Span::styled("│", theme::BORDER));
            }

            let pos = Pos::new(row, col).expect("row si col sunt in 0..9");
            let text = match game.board().get(pos).value() {
                Some(digit) => format!(" {} ", digit.get()),
                None => " · ".to_string(),
            };

            spans.push(Span::styled(text, cell_style(game, pos)));
        }
        spans.push(Span::styled("│", theme::BORDER));
        lines.push(Line::from(spans));
    }

    lines.push(Line::styled(
        "└─────────┴─────────┴─────────┘",
        theme::BORDER,
    ));
    lines
}

fn center(area: Rect, width: u16, height: u16) -> Rect {
    let [area] = Layout::horizontal([Constraint::Length(width)])
        .flex(Flex::Center)
        .areas(area);
    let [area] = Layout::vertical([Constraint::Length(height)])
        .flex(Flex::Center)
        .areas(area);
    area
}

pub fn draw(frame: &mut Frame, app: &App, now: Instant) {
    let game = app.game();
    let area = center(frame.area(), AREA_WIDTH, AREA_HEIGHT);

    let [board_row, _spacer, status_row, help_row1, help_row2] = Layout::vertical([
        Constraint::Length(BOARD_HEIGHT),
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(1),
    ])
    .areas(area);

    let [board_area] = Layout::horizontal([Constraint::Length(BOARD_WIDTH)])
        .flex(Flex::Center)
        .areas(board_row);

    let board = Paragraph::new(board_lines(game));
    frame.render_widget(board, board_area);

    let mode = match game.check_mode() {
        CheckMode::Conflicts => "Conflicts",
        CheckMode::Strict => "Strict",
    };
    let status_text = format!(
        "{} · {} · Mod: {mode}",
        game.difficulty(),
        format_duration(game.elapsed(now))
    );
    let status = Paragraph::new(status_text).alignment(Alignment::Center);
    frame.render_widget(status, status_row);

    let help1 =
        Paragraph::new("←↑↓→/wasd muta · 1-9 scrie · 0 sterge").alignment(Alignment::Center);
    let help2 = Paragraph::new("m mod · p pauza · q iesire").alignment(Alignment::Center);
    frame.render_widget(help1, help_row1);
    frame.render_widget(help2, help_row2);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::difficulty::Difficulty;
    use crate::domain::generator::Puzzle;
    use crate::domain::grid::Grid;
    use crate::domain::types::Digit;
    use crate::game::action::Action;
    use ratatui::style::{Color, Modifier};
    use ratatui::{Terminal, backend::TestBackend};

    const PUZZLE: &str =
        "53..7....6..195....98....6.8...6...34..8.3..17...2...6.6....28....419..5....8..79";

    fn p(row: u8, col: u8) -> Pos {
        Pos::new(row, col).expect("poz valida")
    }

    fn d(value: u8) -> Digit {
        Digit::new(value).expect("cifra valida")
    }

    fn sample_game(now: Instant) -> Game {
        let grid: Grid = PUZZLE.parse().unwrap();
        let puzzle = Puzzle::from_givens(grid, Difficulty::Medium).unwrap();
        Game::new(puzzle, now)
    }

    #[test]
    fn cell_styles_layered_correctly() {
        let now = Instant::now();
        let mut game = sample_game(now);

        let cursor_style = cell_style(&game, p(0, 0));
        assert!(cursor_style.add_modifier.contains(Modifier::REVERSED));
        assert!(cursor_style.add_modifier.contains(Modifier::BOLD));

        let given_peer = cell_style(&game, p(0, 1));
        assert!(given_peer.add_modifier.contains(Modifier::BOLD));
        assert_eq!(given_peer.bg, Some(Color::DarkGray));

        let unrelated = cell_style(&game, p(4, 4));
        assert_eq!(unrelated.bg, None);

        game.update(Action::MoveTo(p(0, 2)), now);
        game.update(Action::Enter(d(5)), now);
        game.update(Action::MoveTo(p(0, 8)), now);

        let err_peer = cell_style(&game, p(0, 2));
        assert_eq!(err_peer.fg, Some(Color::Red));
        assert!(err_peer.add_modifier.contains(Modifier::BOLD));
        assert_eq!(err_peer.bg, Some(Color::DarkGray));
    }

    #[test]
    fn board_renders_in_buffer() {
        let now = Instant::now();
        let app = App::new(sample_game(now));

        let mut terminal = Terminal::new(TestBackend::new(50, 22)).unwrap();
        terminal.draw(|frame| draw(frame, &app, now)).unwrap();

        let buffer = terminal.backend().buffer();
        let rendered_lines: Vec<String> = (0..buffer.area.height)
            .map(|y| {
                (0..buffer.area.width)
                    .map(|x| buffer[(x, y)].symbol())
                    .collect()
            })
            .collect();

        assert!(
            rendered_lines
                .iter()
                .any(|line| line.contains("│ 5  3  · │")),
            "ecranul desenat:\n{}",
            rendered_lines.join("\n")
        );
        assert!(
            rendered_lines
                .iter()
                .any(|line| line.contains("Medium · 00:00 · Mod: Conflicts")),
            "ecranul desenat:\n{}",
            rendered_lines.join("\n")
        );
    }
}
