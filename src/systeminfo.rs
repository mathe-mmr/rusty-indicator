use std::fmt::Write;
use tracing::{instrument, warn};
use sysinfo::{
    System, RefreshKind, MemoryRefreshKind, CpuRefreshKind
};

mod cpu;
mod memory;
pub struct SystemInfo {
    pub cpu: cpu::Cpu,
    pub swap: memory::Memory,
    pub ram: memory::Memory,
    sys_refresh_kind: RefreshKind,
    sys: System
}

impl SystemInfo {
    #[instrument(level = "warn", name = "new_systeminfo_instance")]
    pub fn new() -> Self {
        let sys_refresh_kind = RefreshKind::nothing().with_cpu(CpuRefreshKind::everything()).with_memory(MemoryRefreshKind::everything());
        let sys = System::new_with_specifics(sys_refresh_kind).unwrap(); // * aborting is necessary in this case

        let cpu = cpu::Cpu::new(sys.cpus().len() as u8);

        let swap = memory::Memory::new(sys.total_swap());

        let ram = memory::Memory::new(sys.total_memory());

        return Self {
            cpu,
            swap,
            ram,
            sys_refresh_kind,
            sys
        }       
    }
    
    pub fn update(&mut self) {
        self.sys.refresh_specifics(self.sys_refresh_kind);

        for (i, cpu) in self.sys.cpus().iter().enumerate() {
            // TODO: Implement temperature, which requires outside library or smth
            self.cpu.cores[i].usage = cpu.usage();
        }

        self.ram.update(self.sys.available_memory());
        self.swap.update(self.sys.used_swap()); // * No available swap :(

        // * Huh, it's over
    }
}
