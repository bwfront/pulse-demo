//! Network panel.

use ratatui::Frame;
use ratatui::layout::Rect;

use super::{Sources, render_placeholder};

#[derive(Default)]
pub struct NetworkPanel {}

impl NetworkPanel {
    pub fn update(&mut self, _sources: &Sources) {}

    pub fn render(&self, frame: &mut Frame, area: Rect) {
        render_placeholder(frame, area, "Network");
    }
}
