//! pulse: a live system dashboard for the terminal.

mod app;
mod panels;

use std::io;
use std::time::{Duration, Instant};

use ratatui::crossterm::event::{self, Event, KeyCode, KeyEventKind};

use app::App;

/// How often the dashboard samples the system.
const TICK: Duration = Duration::from_millis(1000);

fn main() -> io::Result<()> {
    let mut terminal = ratatui::init();
    let result = run(&mut terminal);
    ratatui::restore();
    result
}

fn run(terminal: &mut ratatui::DefaultTerminal) -> io::Result<()> {
    let mut app = App::new().map_err(io::Error::other)?;
    let mut last_tick = Instant::now();
    let mut show_help = false;
    loop {
        terminal.draw(|frame| {
            app.render(frame);
            if show_help {
                panels::render_help(frame);
            }
        })?;
        let timeout = TICK.saturating_sub(last_tick.elapsed());
        if event::poll(timeout)?
            && let Event::Key(key) = event::read()?
            && key.kind == KeyEventKind::Press
            && handle_key(key.code, &mut show_help)
        {
            return Ok(());
        }
        if last_tick.elapsed() >= TICK {
            app.tick();
            last_tick = Instant::now();
        }
    }
}

/// Returns whether the key press should quit the dashboard.
fn handle_key(code: KeyCode, show_help: &mut bool) -> bool {
    match code {
        KeyCode::Char('?') => *show_help = !*show_help,
        KeyCode::Esc if *show_help => *show_help = false,
        KeyCode::Char('q') | KeyCode::Esc => return true,
        _ => {}
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn question_mark_toggles_help() {
        let mut show_help = false;
        assert!(!handle_key(KeyCode::Char('?'), &mut show_help));
        assert!(show_help);
        assert!(!handle_key(KeyCode::Char('?'), &mut show_help));
        assert!(!show_help);
    }

    #[test]
    fn escape_closes_open_help() {
        let mut show_help = true;
        assert!(!handle_key(KeyCode::Esc, &mut show_help));
        assert!(!show_help);
    }

    #[test]
    fn escape_quits_when_help_is_closed() {
        let mut show_help = false;
        assert!(handle_key(KeyCode::Esc, &mut show_help));
    }

    #[test]
    fn q_quits_with_or_without_help() {
        for mut show_help in [false, true] {
            assert!(handle_key(KeyCode::Char('q'), &mut show_help));
        }
    }

    #[test]
    fn unrelated_keys_leave_help_unchanged() {
        for visible in [false, true] {
            let mut show_help = visible;
            assert!(!handle_key(KeyCode::Char('x'), &mut show_help));
            assert_eq!(show_help, visible);
        }
    }
}
