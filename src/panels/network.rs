//! Network panel.

use ratatui::Frame;
use ratatui::layout::Rect;

use ratatui::style::Stylize;
use ratatui::widgets::{Block, Paragraph};

use super::Sources;

#[derive(Default)]
pub struct NetworkPanel {}

impl NetworkPanel {
    pub fn update(&mut self, _sources: &Sources) {}

    pub fn render(&self, frame: &mut Frame, area: Rect) {
        let block = Block::bordered().title(" Network ");
        frame.render_widget(Paragraph::new("not built yet".dim()).block(block), area);
    }
}
