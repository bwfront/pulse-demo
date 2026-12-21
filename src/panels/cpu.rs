//! CPU panel.

use std::collections::VecDeque;

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::Span;
use ratatui::widgets::{Block, LineGauge, RenderDirection, Sparkline, SparklineBar};
use sysinfo::Cpu;

use super::Sources;

const HISTORY_LEN: usize = 60;

#[derive(Default)]
pub struct CpuPanel {
    history: VecDeque<f32>,
    cores: Vec<f32>,
}

impl CpuPanel {
    pub fn update(&mut self, sources: &Sources) {
        record_sample(&mut self.history, sources.system.global_cpu_usage());
        self.cores.clear();
        self.cores
            .extend(sources.system.cpus().iter().map(Cpu::usage));
    }

    pub fn render(&self, frame: &mut Frame, area: Rect) {
        let current = self.history.back().copied().unwrap_or_default();
        let block = Block::bordered().title(format!(" CPU {} ", format_percent(current)));
        let inner = block.inner(area);
        frame.render_widget(block, area);
        if inner.is_empty() {
            return;
        }

        let digits = self.cores.len().max(1).ilog10() as usize + 1;
        // Reserve room in each column for the core label, the bar, and spacing.
        let column_width = "CPU  100.0 %".len() + digits + 3;
        let max_columns = ((usize::from(inner.width) + 1) / column_width).max(1);
        let core_rows = self.cores.len().div_ceil(max_columns);
        let history_height = usize::from(inner.height)
            .saturating_sub(core_rows)
            .clamp(1, 3) as u16;
        let [history_area, cores_area] =
            Layout::vertical([Constraint::Length(history_height), Constraint::Fill(1)])
                .areas(inner);

        let samples: Vec<_> = self
            .history
            .iter()
            .rev()
            .take(usize::from(history_area.width))
            .map(|&usage| {
                SparklineBar::from((bounded_usage(usage) * 10.0).round() as u64)
                    .style(Style::new().fg(usage_color(usage)))
            })
            .collect();
        frame.render_widget(
            Sparkline::default()
                .max(1000)
                .direction(RenderDirection::RightToLeft)
                .data(samples),
            history_area,
        );

        render_cores(frame, cores_area, &self.cores, digits, max_columns);
    }
}

fn record_sample(history: &mut VecDeque<f32>, usage: f32) {
    if history.len() == HISTORY_LEN {
        history.pop_front();
    }
    history.push_back(usage);
}

fn render_cores(frame: &mut Frame, area: Rect, cores: &[f32], digits: usize, max_columns: usize) {
    if area.is_empty() || cores.is_empty() {
        return;
    }

    let rows = usize::from(area.height);
    let columns = cores.len().div_ceil(rows).min(max_columns);
    let areas = Layout::horizontal(vec![Constraint::Fill(1); columns])
        .spacing(1)
        .split(area);
    for (index, (column, core_usages)) in areas.iter().zip(cores.chunks(rows)).enumerate() {
        let first_core = index * rows + 1;
        for (row, &usage) in core_usages.iter().enumerate() {
            let core = first_core + row;
            let percent = format_percent(usage);
            let color = usage_color(usage);
            let label = Span::styled(format!("CPU {core:<digits$} {percent:>7}"), color);
            let gauge = LineGauge::default()
                .label(label)
                .ratio(f64::from(bounded_usage(usage)) / 100.0)
                .filled_symbol("━")
                .filled_style(color)
                .unfilled_style(Style::new().fg(color).add_modifier(Modifier::DIM));
            let row_area = Rect::new(column.x, column.y + row as u16, column.width, 1);
            frame.render_widget(gauge, row_area);
        }
    }
}

fn usage_color(usage: f32) -> Color {
    if usage >= 80.0 {
        Color::Red
    } else if usage >= 50.0 {
        Color::Yellow
    } else {
        Color::Green
    }
}

fn bounded_usage(usage: f32) -> f32 {
    if usage.is_nan() {
        return 0.0;
    }
    usage.clamp(0.0, 100.0)
}

/// Formats a usage value as a percentage with one decimal.
fn format_percent(value: f32) -> String {
    format!("{:.1} %", bounded_usage(value))
}

#[cfg(test)]
mod tests {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use ratatui::buffer::Buffer;

    use super::*;

    #[test]
    fn keeps_only_the_latest_sixty_samples_in_order() {
        let mut history = VecDeque::new();
        for value in 0..HISTORY_LEN {
            record_sample(&mut history, value as f32);
        }
        assert_eq!(history.len(), 60);
        assert_eq!(history.front(), Some(&0.0));

        for value in HISTORY_LEN..HISTORY_LEN + 10 {
            record_sample(&mut history, value as f32);
        }
        assert!(history.into_iter().eq((10..70).map(|value| value as f32)));
    }

    #[test]
    fn selects_color_at_each_threshold() {
        assert_eq!(usage_color(0.0), Color::Green);
        assert_eq!(usage_color(49.99), Color::Green);
        assert_eq!(usage_color(50.0), Color::Yellow);
        assert_eq!(usage_color(79.99), Color::Yellow);
        assert_eq!(usage_color(80.0), Color::Red);
        assert_eq!(usage_color(100.0), Color::Red);
    }

    #[test]
    fn formats_with_one_decimal() {
        assert_eq!(format_percent(23.456), "23.5 %");
    }

    #[test]
    fn clamps_out_of_range_values() {
        assert_eq!(format_percent(-3.0), "0.0 %");
        assert_eq!(format_percent(140.0), "100.0 %");
        assert_eq!(format_percent(f32::NAN), "0.0 %");
    }

    #[test]
    fn renders_current_total_and_individually_colored_history_and_cores() {
        let panel = CpuPanel {
            history: VecDeque::from([25.0, 50.0, 80.0]),
            cores: vec![25.0, 50.0, 80.0],
        };
        let buffer = render_panel(&panel, 32, 8);
        assert!(row_text(&buffer, 0).contains(" CPU 80.0 % "));

        for (index, (color, filled, percent)) in [
            (Color::Green, 4, "25.0 %"),
            (Color::Yellow, 8, "50.0 %"),
            (Color::Red, 12, "80.0 %"),
        ]
        .into_iter()
        .enumerate()
        {
            let sample = &buffer[(28 + index as u16, 3)];
            assert_ne!(sample.symbol(), " ");
            assert_eq!(sample.fg, color);

            let row = 4 + index as u16;
            assert!(row_text(&buffer, row).contains(&format!("CPU {}  {percent}", index + 1)));
            let bar: Vec<_> = (1..31)
                .map(|x| &buffer[(x, row)])
                .filter(|cell| cell.symbol() == "━")
                .collect();
            assert_eq!(bar.len(), filled);
            assert!(bar.iter().all(|cell| cell.fg == color));
            let track = &buffer[(30, row)];
            assert_eq!(track.symbol(), "─");
            assert_eq!(track.fg, color);
            assert!(track.modifier.contains(Modifier::DIM));
        }
        assert_eq!(buffer[(29, 1)].symbol(), " ");
        assert_ne!(buffer[(30, 1)].symbol(), " ");
    }

    #[test]
    fn fits_cores_in_columns_when_the_panel_is_short() {
        let panel = CpuPanel {
            cores: vec![100.0; 12],
            ..CpuPanel::default()
        };
        let buffer = render_panel(&panel, 38, 11);
        for row in 0..6 {
            let line = row_text(&buffer, 4 + row);
            assert!(line.contains(&format!("CPU {:<2} 100.0 %", row + 1)));
            assert!(line.contains(&format!("CPU {:<2} 100.0 %", row + 7)));
        }
    }

    #[test]
    fn shows_the_newest_samples_when_space_is_limited() {
        let panel = CpuPanel {
            history: VecDeque::from([99.0, 25.0, 50.0, 80.0]),
            cores: vec![50.0],
        };
        let buffer = render_panel(&panel, 5, 3);
        assert_eq!(buffer[(1, 1)].fg, Color::Green);
        assert_eq!(buffer[(2, 1)].fg, Color::Yellow);
        assert_eq!(buffer[(3, 1)].fg, Color::Red);
        render_panel(&panel, 2, 2);
    }

    fn render_panel(panel: &CpuPanel, width: u16, height: u16) -> Buffer {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal
            .draw(|frame| panel.render(frame, frame.area()))
            .unwrap();
        terminal.backend().buffer().clone()
    }

    fn row_text(buffer: &Buffer, y: u16) -> String {
        (0..buffer.area.width)
            .map(|x| buffer[(x, y)].symbol())
            .collect()
    }
}
