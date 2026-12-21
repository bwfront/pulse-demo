//! Processes panel.

use ratatui::Frame;
use ratatui::layout::Rect;

use super::{Sources, render_placeholder};

#[derive(Default)]
pub struct ProcessPanel {}

impl ProcessPanel {
    pub fn update(&mut self, _sources: &Sources) {}

    pub fn render(&self, frame: &mut Frame, area: Rect) {
        render_placeholder(frame, area, "Processes");
    }
}
