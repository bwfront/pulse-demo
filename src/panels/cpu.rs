//! CPU panel.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::widgets::{Block, Paragraph};

use super::Sources;

#[derive(Default)]
pub struct CpuPanel {
    usage: f32,
}

impl CpuPanel {
    pub fn update(&mut self, sources: &Sources) {
        self.usage = sources.system.global_cpu_usage();
    }

    pub fn render(&self, frame: &mut Frame, area: Rect) {
        let block = Block::bordered().title(" CPU ");
        frame.render_widget(
            Paragraph::new(format_percent(self.usage)).block(block),
            area,
        );
    }
}

/// Formats a usage value as a percentage with one decimal.
fn format_percent(value: f32) -> String {
    format!("{:.1} %", value.clamp(0.0, 100.0))
}

#[cfg(test)]
mod tests {
    use super::format_percent;

    #[test]
    fn formats_with_one_decimal() {
        assert_eq!(format_percent(23.456), "23.5 %");
    }

    #[test]
    fn clamps_out_of_range_values() {
        assert_eq!(format_percent(-3.0), "0.0 %");
        assert_eq!(format_percent(140.0), "100.0 %");
    }
}
