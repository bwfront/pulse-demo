//! Memory panel: RAM and swap usage as gauges.

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Style, Stylize};
use ratatui::text::Line;
use ratatui::widgets::{Block, Gauge};

use super::Sources;

const BYTES_PER_GIB: f64 = 1024.0 * 1024.0 * 1024.0;

#[derive(Default)]
pub struct MemoryPanel {
    ram: Usage,
    swap: Usage,
}

/// Used and total bytes of one memory kind.
#[derive(Default, Clone, Copy, Debug, PartialEq)]
struct Usage {
    used: u64,
    total: u64,
}

impl MemoryPanel {
    pub fn update(&mut self, sources: &Sources) {
        let system = sources.system;
        self.ram = Usage {
            used: system.used_memory(),
            total: system.total_memory(),
        };
        self.swap = Usage {
            used: system.used_swap(),
            total: system.total_swap(),
        };
    }

    pub fn render(&self, frame: &mut Frame, area: Rect) {
        let block = Block::bordered().title(" Memory ");
        let inner = block.inner(area);
        frame.render_widget(block, area);
        let [ram_title, ram_gauge, _, swap_title, swap_gauge] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .areas(inner);
        render_gauge(frame, ram_title, ram_gauge, "RAM", self.ram, None);
        render_gauge(
            frame,
            swap_title,
            swap_gauge,
            "Swap",
            self.swap,
            Some("no swap"),
        );
    }
}

/// Draws a title row and a gauge row. With a zero total, `empty_label`
/// (if given) replaces the used / total label.
fn render_gauge(
    frame: &mut Frame,
    title_area: Rect,
    gauge_area: Rect,
    title: &str,
    usage: Usage,
    empty_label: Option<&str>,
) {
    frame.render_widget(Line::from(title.bold()), title_area);
    let percent = percent(usage.used, usage.total);
    let label = match empty_label {
        Some(empty) if usage.total == 0 => empty.to_string(),
        _ => format!(
            "{} GiB  {percent:.0} %",
            format_used_total(usage.used, usage.total)
        ),
    };
    let gauge = Gauge::default()
        .gauge_style(Style::new().fg(usage_color(percent)).bg(Color::DarkGray))
        .ratio(percent / 100.0)
        .label(label);
    frame.render_widget(gauge, gauge_area);
}

/// Formats used and total bytes as GiB with one decimal, e.g. `11.2 / 18.0`.
fn format_used_total(used: u64, total: u64) -> String {
    format!("{:.1} / {:.1}", to_gib(used), to_gib(total))
}

fn to_gib(bytes: u64) -> f64 {
    bytes as f64 / BYTES_PER_GIB
}

/// Share of `total` that is `used`, in percent from 0 to 100.
/// A zero total counts as 0 % rather than dividing by zero.
fn percent(used: u64, total: u64) -> f64 {
    if total == 0 {
        return 0.0;
    }
    (used as f64 / total as f64 * 100.0).clamp(0.0, 100.0)
}

/// Green below 60 %, yellow from 60 %, red from 85 %.
fn usage_color(percent: f64) -> Color {
    if percent >= 85.0 {
        Color::Red
    } else if percent >= 60.0 {
        Color::Yellow
    } else {
        Color::Green
    }
}

#[cfg(test)]
mod tests {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    use super::*;

    const GIB: u64 = 1024 * 1024 * 1024;

    #[test]
    fn formats_used_and_total_in_gib_with_one_decimal() {
        assert_eq!(format_used_total(GIB * 112 / 10, GIB * 18), "11.2 / 18.0");
        assert_eq!(format_used_total(0, 0), "0.0 / 0.0");
    }

    #[test]
    fn percent_with_zero_total_is_zero() {
        assert_eq!(percent(0, 0), 0.0);
        assert_eq!(percent(5, 0), 0.0);
    }

    #[test]
    fn percent_of_total() {
        assert_eq!(percent(GIB, GIB * 4), 25.0);
        assert_eq!(percent(GIB * 5, GIB * 4), 100.0);
    }

    #[test]
    fn color_thresholds() {
        assert_eq!(usage_color(0.0), Color::Green);
        assert_eq!(usage_color(59.9), Color::Green);
        assert_eq!(usage_color(60.0), Color::Yellow);
        assert_eq!(usage_color(84.9), Color::Yellow);
        assert_eq!(usage_color(85.0), Color::Red);
        assert_eq!(usage_color(100.0), Color::Red);
    }

    fn render_panel(panel: &MemoryPanel) -> Vec<String> {
        let (width, height) = (40, 7);
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal
            .draw(|frame| panel.render(frame, frame.area()))
            .unwrap();
        let buffer = terminal.backend().buffer();
        (0..height)
            .map(|y| (0..width).map(|x| buffer[(x, y)].symbol()).collect())
            .collect()
    }

    #[test]
    fn shows_ram_and_swap_gauges() {
        let panel = MemoryPanel {
            ram: Usage {
                used: GIB * 9,
                total: GIB * 12,
            },
            swap: Usage {
                used: GIB,
                total: GIB * 4,
            },
        };
        let rows = render_panel(&panel);
        assert!(rows[1].contains("RAM"));
        assert!(rows[2].contains("9.0 / 12.0 GiB  75 %"), "{}", rows[2]);
        assert!(rows[4].contains("Swap"));
        assert!(rows[5].contains("1.0 / 4.0 GiB  25 %"), "{}", rows[5]);
    }

    #[test]
    fn shows_no_swap_without_swap() {
        let panel = MemoryPanel {
            ram: Usage {
                used: GIB,
                total: GIB * 2,
            },
            swap: Usage::default(),
        };
        let rows = render_panel(&panel);
        assert!(rows[5].contains("no swap"), "{}", rows[5]);
    }
}
