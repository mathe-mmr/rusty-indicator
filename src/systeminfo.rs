use std::fmt::Write;
use tracing::{instrument, warn};
use sysinfo::{
    System, RefreshKind, MemoryRefreshKind, CpuRefreshKind
};

mod cpu;
mod memory;
pub struct SystemInfo {
    pub cpu: cpu::Cpu,
    pub gpu: cpu::Cpu,
    pub swap: memory::Memory,
    pub ram: memory::Memory,
    sys_refresh_kind: RefreshKind
}

impl SystemInfo {
    #[instrument(level = "warn", name = "new_systeminfo_instance")]
    pub fn new() -> Self {
        let sys_refresh_kind = RefreshKind::nothing().with_cpu(CpuRefreshKind::everything()).with_memory(MemoryRefreshKind::everything());
        let system = System::new_with_specifics(sys_refresh_kind).unwrap(); // * aborting is necessary in this case
    }
}
