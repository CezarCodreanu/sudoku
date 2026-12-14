use std::time::Instant;

use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Flex, Layout, Rect};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use crate::domain::difficulty::Difficulty;
use crate::domain::types::Pos;
use crate::game::board::Cell;
use crate::game::state::{Game, Status};

use super::app::{App, Screen};
use super::format::format_duration;
use super::theme;

const BOARD_WIDTH: u16 = 31;
const BOARD_HEIGHT: u16 = 13;
const AREA_WIDTH: u16 = 44;
const AREA_HEIGHT: u16 = BOARD_HEIGHT + 4;

fn cell_style(game: &Game, pos: Pos) -> Style {
    let cursor = game.cursor();
    let cell = game.board().get(pos);
    let cursor_digit = game.board().get(cursor).value();

    let mut style = Style::default();

    let is_peer = pos.row() == cursor.row()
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
        Cell::Given(_) => style = style.patch(theme::GIVEN),
        Cell::Filled(_) => style = style.patch(theme::FILLED),
        Cell::Empty => {}
    }

    if game.is_error(pos) {
        style = style.patch(theme::ERROR);
    }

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

    //toate cele 81 de pozitii, rand cu rand, impartite in bucati de cate 9
    let positions: Vec<Pos> = Pos::all().collect();
    for (row, row_positions) in positions.chunks(9).enumerate() {
        if row > 0 && row % 3 == 0 {
            lines.push(Line::styled(
                "├─────────┼─────────┼─────────┤",
                theme::BORDER,
            ));
        }

        let mut spans = Vec::with_capacity(13);
        for (col, &pos) in row_positions.iter().enumerate() {
            if col % 3 == 0 {
                spans.push(Span::styled("│", theme::BORDER));
            }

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

fn draw_menu(frame: &mut Frame, selected: Difficulty) {
    let area = center(frame.area(), AREA_WIDTH, AREA_HEIGHT);

    let [_, title_row, _, options_area, _, help_row, _] = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(1),
        Constraint::Length(2),
        Constraint::Length(3),
        Constraint::Length(2),
        Constraint::Length(1),
        Constraint::Fill(1),
    ])
    .areas(area);

    let title = Paragraph::new("S U D O K U")
        .style(theme::TITLE)
        .alignment(Alignment::Center);
    frame.render_widget(title, title_row);

    let lines: Vec<Line<'static>> = Difficulty::ALL
        .iter()
        .map(|&diff| {
            let range = diff.clue_range();
            let marker = if diff == selected { "▶" } else { " " };
            let style = if diff == selected {
                theme::SELECTED
            } else {
                Style::default()
            };
            let label = diff.to_string();
            Line::styled(
                format!(
                    "{marker} {label:<8} {}-{} indicii",
                    range.start(),
                    range.end()
                ),
                style,
            )
        })
        .collect();

    let [options_centered] = Layout::horizontal([Constraint::Length(26)])
        .flex(Flex::Center)
        .areas(options_area);
    frame.render_widget(Paragraph::new(lines), options_centered);

    let help = Paragraph::new("↑↓ alege · Enter start · 1-3 · q iesire")
        .style(theme::DIM)
        .alignment(Alignment::Center);
    frame.render_widget(help, help_row);
}

fn draw_game(frame: &mut Frame, game: &Game, now: Instant) {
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

    frame.render_widget(Paragraph::new(board_lines(game)), board_area);

    let elapsed = format_duration(game.elapsed(now));
    let (status_text, status_style, help1_text, help2_text) = match game.status() {
        Status::Won => (
            format!("Rezolvat! {} in {elapsed}", game.difficulty()),
            theme::WON,
            "n/Enter meniu · q iesire",
            "",
        ),
        Status::Playing => (
            format!("{} · {elapsed}", game.difficulty()),
            Style::default(),
            "←↑↓→/wasd muta · 1-9 scrie · 0/del sterge",
            "m mod · n meniu · q iesire",
        ),
    };
    frame.render_widget(
        Paragraph::new(status_text)
            .style(status_style)
            .alignment(Alignment::Center),
        status_row,
    );

    let help1 = Paragraph::new(help1_text)
        .style(theme::DIM)
        .alignment(Alignment::Center);
    let help2 = Paragraph::new(help2_text)
        .style(theme::DIM)
        .alignment(Alignment::Center);
    frame.render_widget(help1, help_row1);
    frame.render_widget(help2, help_row2);
}

pub fn draw<R>(frame: &mut Frame, app: &App<R>, now: Instant) {
    let area = frame.area();
    if area.width < AREA_WIDTH || area.height < AREA_HEIGHT {
        let [row] = Layout::vertical([Constraint::Length(1)])
            .flex(Flex::Center)
            .areas(area);
        let msg = Paragraph::new(format!(
            "Mareste terminalul (minim {AREA_WIDTH}x{AREA_HEIGHT})"
        ))
        .alignment(Alignment::Center);
        frame.render_widget(msg, row);
        return;
    }

    match app.screen() {
        Screen::Menu { selected } => draw_menu(frame, *selected),
        Screen::Game(game) => draw_game(frame, game, now),
    }
}