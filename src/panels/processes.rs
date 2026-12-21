//! Processes panel.

use ratatui::Frame;
use ratatui::layout::{Constraint, Rect};
use ratatui::style::Stylize;
use ratatui::widgets::{Block, Row, Table};

use super::Sources;

const PROCESS_LIMIT: usize = 10;
const NAME_LIMIT: usize = 24;
const HIGH_CPU_PERCENT: f32 = 50.0;

struct ProcessSample {
    name: String,
    cpu_percent: f32,
    memory_bytes: u64,
}

#[derive(Default)]
pub struct ProcessPanel {
    processes: Vec<ProcessSample>,
}

impl ProcessPanel {
    pub fn update(&mut self, sources: &Sources) {
        self.processes.clear();
        self.processes.extend(
            sources
                .system
                .processes()
                .values()
                .map(|process| ProcessSample {
                    name: process.name().to_string_lossy().into_owned(),
                    cpu_percent: process.cpu_usage(),
                    memory_bytes: process.memory(),
                }),
        );
        rank_processes(&mut self.processes);
    }

    pub fn render(&self, frame: &mut Frame, area: Rect) {
        let table = Table::new(
            self.processes.iter().map(process_row),
            [
                Constraint::Min(0),
                Constraint::Length(6),
                Constraint::Length(9),
            ],
        )
        .header(Row::new(["Name", "CPU %", "Memory"]).bold())
        .block(Block::bordered().title(" Processes "));
        frame.render_widget(table, area);
    }
}

fn rank_processes(processes: &mut Vec<ProcessSample>) {
    processes.sort_unstable_by(|a, b| {
        b.cpu_percent
            .total_cmp(&a.cpu_percent)
            .then_with(|| b.memory_bytes.cmp(&a.memory_bytes))
    });
    processes.truncate(PROCESS_LIMIT);
}

fn shorten_name(name: &str) -> String {
    let mut chars = name.chars();
    let mut shortened: String = chars.by_ref().take(NAME_LIMIT).collect();
    if chars.next().is_some() {
        shortened.pop();
        shortened.push('…');
    }
    shortened
}

fn process_row(process: &ProcessSample) -> Row<'static> {
    let row = Row::new([
        shorten_name(&process.name),
        format!("{:.1}", process.cpu_percent),
        format!("{:.0} MB", process.memory_bytes as f64 / 1_000_000.0),
    ]);
    if process.cpu_percent > HIGH_CPU_PERCENT {
        row.yellow()
    } else {
        row
    }
}

#[cfg(test)]
mod tests {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use ratatui::style::Color;

    use super::*;

    fn sample(name: &str, cpu_percent: f32, memory_bytes: u64) -> ProcessSample {
        ProcessSample {
            name: name.into(),
            cpu_percent,
            memory_bytes,
        }
    }

    #[test]
    fn sorts_by_cpu_then_memory_descending() {
        let mut processes = vec![
            sample("less memory", 30.0, 100),
            sample("less CPU", 10.0, 400),
            sample("more memory", 30.0, 200),
            sample("more CPU", 80.0, 50),
        ];
        rank_processes(&mut processes);

        let names: Vec<_> = processes
            .iter()
            .map(|process| process.name.as_str())
            .collect();
        assert_eq!(
            names,
            ["more CPU", "more memory", "less memory", "less CPU"]
        );
    }

    #[test]
    fn keeps_only_the_ten_highest_cpu_processes() {
        let mut processes: Vec<_> = (0..15)
            .map(|cpu| sample("process", cpu as f32, 0))
            .collect();
        rank_processes(&mut processes);

        let cpu: Vec<_> = processes
            .iter()
            .map(|process| process.cpu_percent)
            .collect();
        assert_eq!(cpu, [14.0, 13.0, 12.0, 11.0, 10.0, 9.0, 8.0, 7.0, 6.0, 5.0]);
    }

    #[test]
    fn shortens_only_names_longer_than_24_characters() {
        assert_eq!(shorten_name("pulse"), "pulse");
        assert_eq!(shorten_name(&"é".repeat(24)), "é".repeat(24));
        assert_eq!(
            shorten_name(&"é".repeat(25)),
            format!("{}…", "é".repeat(23))
        );
    }

    #[test]
    fn renders_columns_and_highlights_only_above_50_percent() {
        let panel = ProcessPanel {
            processes: vec![
                sample("abcdefghijklmnopqrstuvwxyz", 120.5, 12_600_000),
                sample("at threshold", 50.0, 1_000_000),
                sample("below threshold", 49.9, 400_000),
            ],
        };
        let mut terminal = Terminal::new(TestBackend::new(44, 6)).unwrap();
        terminal
            .draw(|frame| panel.render(frame, frame.area()))
            .unwrap();

        let buffer = terminal.backend().buffer();
        let row = |y| (1..43).map(|x| buffer[(x, y)].symbol()).collect::<String>();
        assert_eq!(
            row(1).split_whitespace().collect::<Vec<_>>(),
            ["Name", "CPU", "%", "Memory"]
        );
        assert_eq!(
            row(2).split_whitespace().collect::<Vec<_>>(),
            ["abcdefghijklmnopqrstuvw…", "120.5", "13", "MB"]
        );
        assert_eq!(buffer[(1, 2)].fg, Color::Yellow);
        assert_eq!(buffer[(1, 3)].fg, Color::Reset);
        assert_eq!(buffer[(1, 4)].fg, Color::Reset);
    }
}
