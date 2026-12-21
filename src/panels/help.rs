//! Keyboard shortcuts overlay.

use ratatui::Frame;
use ratatui::layout::Constraint;
use ratatui::widgets::{Block, Clear, Paragraph};

pub fn render_help(frame: &mut Frame) {
    let area = frame
        .area()
        .centered(Constraint::Length(32), Constraint::Length(5));
    let shortcuts = "  ?     Show or close help\n  Esc   Close help or quit\n  q     Quit";
    frame.render_widget(Clear, area);
    frame.render_widget(
        Paragraph::new(shortcuts).block(Block::bordered().title(" Keyboard shortcuts ")),
        area,
    );
}

#[cfg(test)]
mod tests {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    use super::*;

    #[test]
    fn shows_shortcuts_in_a_centered_popup() {
        let mut terminal = Terminal::new(TestBackend::new(40, 9)).unwrap();
        let background = ("x".repeat(40) + "\n").repeat(9);
        terminal
            .draw(|frame| {
                frame.render_widget(Paragraph::new(background), frame.area());
                render_help(frame);
            })
            .unwrap();

        let buffer = terminal.backend().buffer();
        let row = |y| (0..40).map(|x| buffer[(x, y)].symbol()).collect::<String>();
        assert_eq!(row(1), "x".repeat(40));
        assert_eq!(row(2), "xxxx┌ Keyboard shortcuts ──────────┐xxxx");
        assert_eq!(row(3), "xxxx│  ?     Show or close help    │xxxx");
        assert_eq!(row(4), "xxxx│  Esc   Close help or quit    │xxxx");
        assert_eq!(row(5), "xxxx│  q     Quit                  │xxxx");
        assert_eq!(row(6), "xxxx└──────────────────────────────┘xxxx");
        assert_eq!(row(7), "x".repeat(40));
    }
}
