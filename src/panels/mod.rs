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

use sysinfo::{Networks, System};

/// Freshly refreshed system data for one tick.
pub struct Sources<'a> {
    pub system: &'a System,
    #[expect(dead_code, reason = "read by the network panel once it is built")]
    pub networks: &'a Networks,
}
