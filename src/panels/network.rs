//! Network panel: live download and upload rates with sparklines.

use std::collections::VecDeque;

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Stylize};
use ratatui::text::Line;
use ratatui::widgets::{Block, RenderDirection, Sparkline};

use super::Sources;

/// How many samples (one per tick) each sparkline keeps.
const HISTORY_LEN: usize = 60;

#[derive(Default)]
pub struct NetworkPanel {
    download: History,
    upload: History,
}

impl NetworkPanel {
    pub fn update(&mut self, sources: &Sources) {
        let (received, transmitted) =
            sources
                .networks
                .values()
                .fold((0u64, 0u64), |(rx, tx), data| {
                    (
                        rx.saturating_add(data.received()),
                        tx.saturating_add(data.transmitted()),
                    )
                });
        self.download.push(received);
        self.upload.push(transmitted);
    }

    pub fn render(&self, frame: &mut Frame, area: Rect) {
        let block = Block::bordered().title(" Network ");
        let inner = block.inner(area);
        frame.render_widget(block, area);
        let [down_label, down_chart, up_label, up_chart] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Fill(1),
            Constraint::Length(1),
            Constraint::Fill(1),
        ])
        .areas(inner);
        render_rate(
            frame,
            [down_label, down_chart],
            "Download",
            &self.download,
            Color::Cyan,
        );
        render_rate(
            frame,
            [up_label, up_chart],
            "Upload",
            &self.upload,
            Color::Magenta,
        );
    }
}

/// Draws a labeled rate line and a sparkline whose newest sample is on the right.
fn render_rate(
    frame: &mut Frame,
    [label, chart]: [Rect; 2],
    name: &str,
    history: &History,
    color: Color,
) {
    let text = format!("{name} {}", format_rate(history.latest()));
    frame.render_widget(Line::from(text).fg(color), label);
    frame.render_widget(
        Sparkline::default()
            .data(history.samples().rev())
            .direction(RenderDirection::RightToLeft)
            .fg(color),
        chart,
    );
}

/// The most recent [`HISTORY_LEN`] byte counts, oldest first.
#[derive(Default)]
struct History {
    samples: VecDeque<u64>,
}

impl History {
    fn push(&mut self, value: u64) {
        if self.samples.len() == HISTORY_LEN {
            self.samples.pop_front();
        }
        self.samples.push_back(value);
    }

    fn latest(&self) -> u64 {
        self.samples.back().copied().unwrap_or(0)
    }

    fn samples(&self) -> impl DoubleEndedIterator<Item = u64> + '_ {
        self.samples.iter().copied()
    }
}

/// Formats bytes per second with one decimal in B/s, KB/s, MB/s or GB/s (1 KB = 1000 B).
fn format_rate(bytes_per_second: u64) -> String {
    const UNITS: [&str; 4] = ["B/s", "KB/s", "MB/s", "GB/s"];
    let mut value = bytes_per_second as f64;
    let mut unit = 0;
    // Step up while the value would print as 1000.0 or more, so that
    // e.g. 999_999 B/s reads "1.0 MB/s" rather than "1000.0 KB/s".
    while unit + 1 < UNITS.len() && value >= 999.95 {
        value /= 1000.0;
        unit += 1;
    }
    format!("{value:.1} {}", UNITS[unit])
}

#[cfg(test)]
mod tests {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    use super::*;

    #[test]
    fn formats_zero() {
        assert_eq!(format_rate(0), "0.0 B/s");
    }

    #[test]
    fn formats_unit_boundaries() {
        assert_eq!(format_rate(999), "999.0 B/s");
        assert_eq!(format_rate(1_000), "1.0 KB/s");
        assert_eq!(format_rate(1_500), "1.5 KB/s");
        assert_eq!(format_rate(999_000), "999.0 KB/s");
        assert_eq!(format_rate(1_000_000), "1.0 MB/s");
        assert_eq!(format_rate(999_900_000), "999.9 MB/s");
        assert_eq!(format_rate(1_000_000_000), "1.0 GB/s");
        assert_eq!(format_rate(2_345_000_000_000), "2345.0 GB/s");
    }

    #[test]
    fn rounding_up_moves_to_the_next_unit() {
        assert_eq!(format_rate(999_999), "1.0 MB/s");
        assert_eq!(format_rate(999_960), "1.0 MB/s");
        assert_eq!(format_rate(999_940), "999.9 KB/s");
    }

    #[test]
    fn empty_history_reports_zero() {
        let history = History::default();
        assert_eq!(history.latest(), 0);
        assert_eq!(history.samples().count(), 0);
    }

    #[test]
    fn history_keeps_the_last_sixty_samples_in_order() {
        let mut history = History::default();
        for value in 1..=75 {
            history.push(value);
        }
        assert_eq!(history.latest(), 75);
        assert_eq!(
            history.samples().collect::<Vec<_>>(),
            (16..=75).collect::<Vec<_>>()
        );
    }

    #[test]
    fn renders_labels_and_newest_sample_on_the_right() {
        let mut panel = NetworkPanel::default();
        for value in [0, 0, 0, 1_500] {
            panel.download.push(value);
            panel.upload.push(value / 3);
        }
        let mut terminal = Terminal::new(TestBackend::new(24, 6)).unwrap();
        terminal
            .draw(|frame| panel.render(frame, frame.area()))
            .unwrap();

        let buffer = terminal.backend().buffer();
        let row = |y| (0..24).map(|x| buffer[(x, y)].symbol()).collect::<String>();
        assert_eq!(row(0), "┌ Network ─────────────┐");
        assert_eq!(row(1), "│Download 1.5 KB/s     │");
        assert_eq!(row(2), "│                     █│");
        assert_eq!(row(3), "│Upload 500.0 B/s      │");
        assert_eq!(row(4), "│                     █│");
        assert_eq!(buffer[(1, 1)].fg, Color::Cyan);
        assert_eq!(buffer[(22, 2)].fg, Color::Cyan);
        assert_eq!(buffer[(1, 3)].fg, Color::Magenta);
        assert_eq!(buffer[(22, 4)].fg, Color::Magenta);
    }
}
