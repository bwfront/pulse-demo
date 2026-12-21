//! Dashboard panels and the keyboard shortcuts overlay.
//! Each system panel updates its own state from [`Sources`] once per tick.

mod cpu;
mod help;
mod memory;
mod network;
mod processes;

pub use cpu::CpuPanel;
pub use help::render_help;
pub use memory::MemoryPanel;
pub use network::NetworkPanel;
pub use processes::ProcessPanel;

use sysinfo::{Networks, System};

/// Freshly refreshed system data for one tick.
pub struct Sources<'a> {
    pub system: &'a System,
    #[expect(dead_code, reason = "read by the network panel once it is built")]
    pub networks: &'a Networks,
}
