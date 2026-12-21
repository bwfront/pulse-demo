//! One module per dashboard panel. Each panel keeps its own state,
//! updates it from [`Sources`] once per tick, and draws itself into its area.

mod cpu;
mod memory;
mod network;
mod processes;

pub use cpu::CpuPanel;
pub use memory::MemoryPanel;
pub use network::NetworkPanel;
pub use processes::ProcessPanel;

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Stylize;
use ratatui::widgets::{Block, Paragraph};
use sysinfo::{Networks, System};

/// Freshly refreshed system data for one tick.
pub struct Sources<'a> {
    pub system: &'a System,
    #[expect(dead_code, reason = "read by the network panel once it is built")]
    pub networks: &'a Networks,
}

/// Draws an empty panel for features that are not built yet.
pub fn render_placeholder(frame: &mut Frame, area: Rect, title: &str) {
    let block = Block::bordered().title(format!(" {title} "));
    frame.render_widget(Paragraph::new("not built yet".dim()).block(block), area);
}
