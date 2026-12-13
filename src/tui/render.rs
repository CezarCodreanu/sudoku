use ratatui::Frame;
use ratatui::widgets::{Block, Paragraph};
use std::time::Instant;

use super::app::App;

pub fn draw(frame: &mut Frame, _app: &App, _now: Instant) {
    let text =
        Paragraph::new("Tip! Apasa q sau Esc ca sa iesi.").block(Block::bordered().title("Sudoku"));
    frame.render_widget(text, frame.area());
}
