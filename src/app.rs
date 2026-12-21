//! Samples the system once per tick and lays out the panels.

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout};
use ratatui::style::Stylize;
use ratatui::text::Line;
use sysinfo::{Networks, ProcessesToUpdate, System};

use crate::panels::{CpuPanel, MemoryPanel, NetworkPanel, ProcessPanel, Sources};

/// The dashboard: system sources plus one state struct per panel.
pub struct App {
    system: System,
    networks: Networks,
    cpu: CpuPanel,
    memory: MemoryPanel,
    network: NetworkPanel,
    processes: ProcessPanel,
}

impl App {
    pub fn new() -> Result<Self, sysinfo::Error> {
        let mut app = Self {
            system: System::new_all()?,
            networks: Networks::new_with_refreshed_list()?,
            cpu: CpuPanel::default(),
            memory: MemoryPanel::default(),
            network: NetworkPanel::default(),
            processes: ProcessPanel::default(),
        };
        app.tick();
        Ok(app)
    }

    /// Refreshes every source and hands the new sample to each panel.
    pub fn tick(&mut self) {
        self.system.refresh_cpu_usage();
        self.system.refresh_memory();
        self.system.refresh_processes(ProcessesToUpdate::All, true);
        self.networks.refresh(true);
        let sources = Sources {
            system: &self.system,
            networks: &self.networks,
        };
        self.cpu.update(&sources);
        self.memory.update(&sources);
        self.network.update(&sources);
        self.processes.update(&sources);
    }

    pub fn render(&self, frame: &mut Frame) {
        let [header, body] =
            Layout::vertical([Constraint::Length(1), Constraint::Fill(1)]).areas(frame.area());
        frame.render_widget(
            Line::from(vec![" pulse ".bold(), "· q to quit".dim()]),
            header,
        );
        let [top, bottom] =
            Layout::vertical([Constraint::Fill(1), Constraint::Fill(1)]).areas(body);
        let [cpu, memory] =
            Layout::horizontal([Constraint::Fill(1), Constraint::Fill(1)]).areas(top);
        let [network, processes] =
            Layout::horizontal([Constraint::Fill(1), Constraint::Fill(1)]).areas(bottom);
        self.cpu.render(frame, cpu);
        self.memory.render(frame, memory);
        self.network.render(frame, network);
        self.processes.render(frame, processes);
    }
}
