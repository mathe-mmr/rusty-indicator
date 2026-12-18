use std::fmt::Write;
use sysinfo::{Components, CpuRefreshKind, MemoryRefreshKind, RefreshKind, System};
use tracing::{debug, instrument, warn};

mod cpu;
mod memory;
pub struct SystemInfo {
    pub cpu: cpu::Cpu,
    pub swap: memory::Memory,
    pub ram: memory::Memory,
    sys_refresh_kind: RefreshKind,
    sys: Option<System>, // * this allows safe recovery from failing to create system object
}

impl SystemInfo {
    #[instrument(level = "debug", name = "new_systeminfo_instance")]
    pub fn new() -> Self {
        let sys_refresh_kind = RefreshKind::nothing()
            .with_cpu(CpuRefreshKind::everything())
            .with_memory(MemoryRefreshKind::everything());
        let mut sys: Option<System> = System::new_with_specifics(sys_refresh_kind)
            .inspect_err(|e| warn!("Failed to create system struct!: {}", e))
            .ok();

        if let Some(mut sys_inner) = sys.as_mut() {
            let cpu = cpu::Cpu::new(sys_inner.cpus().len() as u8);

            let swap = memory::Memory::new(sys_inner.total_swap());

            let ram = memory::Memory::new(sys_inner.total_memory());

            let components = Components::new_with_refreshed_list();

            return Self {
                cpu,
                swap,
                ram,
                sys_refresh_kind,
                sys,
            };
        } else {
            let cpu = cpu::Cpu::new(0);
            let swap = memory::Memory::new(1);
            let ram = memory::Memory::new(1);
            return Self {
                cpu,
                swap,
                ram,
                sys_refresh_kind,
                sys: None,
            };
        }
    }

    pub fn update(&mut self) {
        if let Some(sys) = self.sys.as_mut() {
            sys.refresh_specifics(self.sys_refresh_kind);

            for (i, cpu) in sys.cpus().iter().enumerate() {
                // TODO: Implement temperature, which requires outside library or smth
                // * Update: It uses sysinfo components, and sysinfo components would require me to select the components. ugh.
                self.cpu.cores[i].usage = cpu.usage();
            }

            self.ram.update(sys.available_memory());
            self.swap.update(sys.used_swap()); // * No available swap :(
        }

        // * Huh, it's over
    }
}
