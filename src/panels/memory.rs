//! Memory panel.

use ratatui::Frame;
use ratatui::layout::Rect;

use ratatui::style::Stylize;
use ratatui::widgets::{Block, Paragraph};

use super::Sources;

#[derive(Default)]
pub struct MemoryPanel {}

impl MemoryPanel {
    pub fn update(&mut self, _sources: &Sources) {}

    pub fn render(&self, frame: &mut Frame, area: Rect) {
        let block = Block::bordered().title(" Memory ");
        frame.render_widget(Paragraph::new("not built yet".dim()).block(block), area);
    }
}
