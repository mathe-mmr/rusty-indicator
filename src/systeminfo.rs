use std::fmt::Write;
use sysinfo::{Components, CpuRefreshKind, MemoryRefreshKind, RefreshKind, System};
use tracing::{debug, instrument, trace, warn};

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
    cpu_temp_device: String,
}

impl SystemInfo {
    #[instrument(level = "warn", name = "new_systeminfo_instance")]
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

        let mut components: Option<Components> = Components::new_with_refreshed_list()
            .inspect_err(|e| warn!("Failed to create components struct! {}", e))
            .ok();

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
            cpu_temp_device,
        };
    }

    #[instrument(level = "trace", name = "systeminfo_update")]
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
            trace!("Getting component data");
            /*
                So what's my idea: We get the first word and read it, because it corresponds to the device/driver, which is the (name) field
                If it's the driver we set as the CPU, it adds it to a vector, otherwise, it's thrown out
                After that, what we get is a vector with all the devices which are under the driver
                and, in my case, the name is "{name} Core ID", so we can parse for the first number
                and then get the core!
             */

            com_inner.refresh(true);
            let cpu_temps: Vec<_> = com_inner
                .iter()
                .filter(|c: &&sysinfo::Component| c.label() == self.cpu_temp_device)
                .collect();
            for temp in cpu_temps.iter() {
                let temp_device = temp
                    .label() // * we get the temp label
                    .trim_start() // * we remove any whitespace
                    .split_once(char::is_whitespace) // * split once we find another whitespace
                    .map_or("", |(_, rest)| rest.trim_start()); // * and then remove any leftover whitespace!
                let label_numbers: Vec<i16> = temp_device
                    .split(|c: char| !c.is_numeric()) //* breaks the string when a non digit appears */
                    .filter_map(|s| s.parse::<i16>().ok()) // * Gets da number
                    .collect(); // * Joins everybody

                let cpu_core: usize = label_numbers[0] as usize;
                trace!("Core: {}", cpu_core);
                // TODO: Figure out threads per core on the machine and use that instead of hardcoded 2 threads/core
                if cpu_core < self.cpu.cores.len() {
                    self.cpu.cores[cpu_core].temp = temp.temperature().unwrap_or_default();
                    self.cpu.cores[cpu_core + 1].temp = temp.temperature().unwrap_or_default();
                }
            }
        }
    }
}
