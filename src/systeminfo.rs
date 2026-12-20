use std::fmt::Write;
use sysinfo::{Component, Components, CpuRefreshKind, MemoryRefreshKind, RefreshKind, System};
use tracing::{debug, instrument, trace, warn};

mod cpu;
mod memory;

//  TODO: Parse core num from .label() string
//  TODO: Un-pub struct fields which shouldn't be messed by those outside the struct

#[derive(Debug)]
pub struct SystemInfo {
    cpu: cpu::Cpu,
    swap: memory::Memory,
    ram: memory::Memory,
    sys_refresh_kind: RefreshKind,
    sys: Option<System>, // * this allows safe recovery from failing to create system object
    components: Option<Components>,
    cpu_temp_name: String,
    cpu_general_temp_device: String,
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

        // TODO: Implement first time setup to get those devices:
        let cpu_temp_name = String::from("coretemp");
        let cpu_general_temp_device: String = String::from("Package id");

        return Self {
            cpu,
            swap,
            ram,
            sys_refresh_kind,
            sys,
            components,
            cpu_temp_name,
            cpu_general_temp_device,
        };
    }

    #[instrument(level = "trace", name = "systeminfo_update", skip(self))]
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

            self.cpu.usage = sys.global_cpu_usage();
        }

        if let Some(com_inner) = self.components.as_mut() {
            /*
               So what's my idea: We get the first word and read it, because it corresponds to the device/driver, which is the (name) field
               If it's the driver we set as the CPU, it adds it to a vector, otherwise, it's thrown out
               After that, what we get is a vector with all the devices which are under the driver
               and, in my case, the name is "{name} Core ID", but since the {name} could be a number, we remove the first words
               Then we can parse for the first number we find.
               and then get the core!
            */

            com_inner.refresh(true);
            let mut cpu_cores: Vec<&Component> = Vec::new();
            for comp in com_inner {
                if comp.label().split_whitespace().next() == Some(self.cpu_temp_name.as_str()) {
                    // trace!("{}", comp.label());
                    //* this returns an str with the first word in the label, the {name}, we then compare it to the cpu_core_device*/
                    // * If it is the core device, we push it to our vector.
                    cpu_cores.push(comp);
                }
            }
            for core in cpu_cores.iter() {
                if core.label().contains(self.cpu_general_temp_device.as_str()) {
                    self.cpu.temperature = match core.temperature() {
                        Some(t) => t,
                        None => {
                            warn!("No temperature for cpu package!");
                            0.0
                        }
                };
                    continue;
                }
                let core_string = match core
                    .label()
                    .split_once(char::is_whitespace)
                    .map(|(_, cpu_core)| cpu_core) {
                        Some(s) => s,
                        None => {
                            warn!("Unable to get cpu core number for: {}", core.label());
                            continue // * jus give up on the core
                        } 
                    };
                trace!("{}", core_string);
            }
        }
    }

    // * I saw the sysinfo crate does this, and tought "WOW THAT'S SMART!"
    // * basically, making the ram and cpu fields public would make them mutable, allowing outside functions to mess with it.
    // * So... we use these functions instead, they return an BORROW that's IMMUTABLE to the struct fields
    // * So nobody messes with it! And +, it saves us future headaches! From, y'know, partial moves and stuff.
    // * I know i'm the only dev, but common, you can't be too cozy and safe 

    pub fn cpu(&self) -> &cpu::Cpu {
        return &self.cpu;
    }

    pub fn ram(&self) -> &memory::Memory {
        return &self.ram;
    }

    pub fn swap(&self) -> &memory::Memory {
        return &self.swap;
    }
}
