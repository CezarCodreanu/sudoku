pub mod app;
pub mod format;
pub mod input;
pub mod render;
pub mod theme;

use ratatui::DefaultTerminal;
use ratatui::crossterm::event::{self, Event, KeyEventKind};
use std::time::{Duration, Instant};

use app::App;

const TICK: Duration = Duration::from_millis(200);

pub fn run(terminal: &mut DefaultTerminal, mut app: App) -> anyhow::Result<()> {
    while !app.should_quit() {
        //rulam TUI pana cand se cere quit
        let now = Instant::now();
        terminal.draw(|frame| render::draw(frame, &app, now))?;
        //return eroare daca un ceva esueaza(desenat/citit)
        if event::poll(TICK)?
            && let Event::Key(key) = event::read()?
            && key.kind == KeyEventKind::Press
        {
            app.handle_key(key, Instant::now());
        }
    }
    Ok(())
}
