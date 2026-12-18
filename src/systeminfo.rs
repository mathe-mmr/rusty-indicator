use std::fmt::Write;
use sysinfo::{Components, CpuRefreshKind, MemoryRefreshKind, RefreshKind, System};
use tracing::{debug, field::debug, instrument, warn};

mod cpu;
mod memory;

#[derive(Debug)]
pub struct SystemInfo {
    pub cpu: cpu::Cpu,
    pub swap: memory::Memory,
    pub ram: memory::Memory,
    sys_refresh_kind: RefreshKind,
    sys: Option<System>, // * this allows safe recovery from failing to create system object
    components: Option<Components>,
    cpu_temp_device: String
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

        let cpu: cpu::Cpu;
        let swap: memory::Memory;
        let ram: memory::Memory;

        if let Some(mut sys_inner) = sys.as_mut() {
            cpu = cpu::Cpu::new(sys_inner.cpus().len() as u8);
            swap = memory::Memory::new(sys_inner.total_swap());
            ram = memory::Memory::new(sys_inner.total_memory());
            
        } else {
            cpu = cpu::Cpu::new(0);
            swap = memory::Memory::new(1);
            ram = memory::Memory::new(1);
        }

        let mut components: Option<Components> = Components::new_with_refreshed_list().inspect_err(|e| warn!("Failed to create components struct! {}", e)).ok();

        if let Some(comp) = components.as_mut() {
            comp.refresh(false);
            debug!("Available components:");
            for component in comp.iter() {
                // TODO: Implement selection UI for what device to use
                debug!("{component:?}");
            }
        }

        let cpu_temp_device = String::from("coretemp");


        return Self {
            cpu,
            swap,
            ram,
            sys_refresh_kind,
            sys,
            components,
            cpu_temp_device
        };
    }

    #[instrument(level = "debug", name = "systeminfo_update")]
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

        if let Some(com_inner) = self.components.as_mut() {
            com_inner.refresh(true);
            let cpu_temps: Vec<_> = com_inner.iter().filter(|c| c.label() == self.cpu_temp_device).collect();
            for temp in cpu_temps.iter() {
                    debug!("{temp:?}");
                }
        }
    }
}
