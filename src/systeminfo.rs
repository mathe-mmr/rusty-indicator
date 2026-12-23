use std::{fmt::Write, mem};
use sysinfo::{Component, Components, CpuRefreshKind, MemoryRefreshKind, RefreshKind, System};
use tracing::{debug, instrument, trace, warn};

use crate::systeminfo::cpu::Manufacturer;

mod cpu;
mod memory;

//  TODO: Parse core num from .label() string
//  TODO: Un-pub struct fields which shouldn't be messed by those outside the struct

#[derive(Debug)]
pub struct SystemInfo {
    cpu: Option<cpu::Cpu>, // TODO: Implement option<> for these
    swap: Option<memory::Memory>,
    ram: Option<memory::Memory>,
    sys_refresh_kind: RefreshKind,
    sys: Option<System>, // * this allows safe recovery from failing to create system object
    components: Option<Components>,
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

        let cpu: Option<cpu::Cpu>;
        let swap: Option<memory::Memory>;
        let ram: Option<memory::Memory>;
        let cpu_temp_name: Option<String>;
        let cpu_general_temp_device: Option<String>;

        if let Some(mut sys_inner) = sys.as_mut() {
            cpu = Some(cpu::Cpu::new(
                sys_inner.cpus().len() as u8,
                sys_inner.cpus()[0].brand(),
            ));
            swap = Some(memory::Memory::new(sys_inner.total_swap()));
            ram = Some(memory::Memory::new(sys_inner.total_memory()));

        } else {
            cpu = None;
            swap = None;
            ram = None;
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

        return Self {
            cpu,
            swap,
            ram,
            sys_refresh_kind,
            sys,
            components,
        };
    }

    #[instrument(level = "trace", name = "systeminfo_update", skip(self))]
    pub fn update(&mut self) {
        if let Some(sys) = self.sys.as_mut() {
            sys.refresh_specifics(self.sys_refresh_kind);

            if let Some(self_cpu) = self.cpu.as_mut() {
                for (i, cpu) in sys.cpus().iter().enumerate() {
                    // TODO: Implement temperature, which requires outside library or smth
                    // * Update: It uses sysinfo components, and sysinfo components would require me to select the components. ugh.
                    self_cpu.cores[i].usage = cpu.usage();
                }
            }

            if let Some(ram) = self.ram.as_mut() {
                ram.update(sys.available_memory());
            }
            if let Some(swap) = self.swap.as_mut() {
                swap.update(sys.used_swap());
            }
            if let Some(cpu) = self.cpu.as_mut() {
                cpu.usage = sys.global_cpu_usage();
            }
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


            if let Some(cpu_in) = &mut self.cpu{
                if let Some(manu) = cpu_in.manufacturer() {
                    match manu {
                        Manufacturer::Amd => {
                            let comps = seek_comps_amd(&com_inner);

                        },
                        Manufacturer::Intel => {
                            let comps = seek_comps_intel(&com_inner);

                        }   
                    }
                }
            }
        }
    }

    // * I saw the sysinfo crate does this, and tought "WOW THAT'S SMART!"
    // * basically, making the ram and cpu fields public would make them mutable, allowing outside functions to mess with it.
    // * So... we use these functions instead, they return an BORROW that's IMMUTABLE to the struct fields
    // * So nobody messes with it! And +, it saves us future headaches! From, y'know, partial moves and stuff.
    // * I know i'm the only dev, but common, you can't be too cozy and safe

    pub fn cpu(&self) -> &Option<cpu::Cpu> {
        return &self.cpu;
    }

    pub fn ram(&self) -> &Option<memory::Memory> {
        return &self.ram;
    }

    pub fn swap(&self) -> &Option<memory::Memory> {
        return &self.swap;
    }
}

fn seek_comps_amd(comps: &Components) -> Vec<&Component> {
    let mut found_comps: Vec<&Component> = Vec::new();
    
    for comp in comps {
        match comp.label() {
            s if s.contains("k10temp") => found_comps.push(comp),
            s if s.contains("zenpower3") => found_comps.push(comp),
            s if s.contains("zenpower5") => found_comps.push(comp),
            _ => continue
        }
    }

    return found_comps;
}

fn seek_comps_intel(comps: &Components) -> Vec<&Component> {
    let mut found_comps: Vec<&Component> = Vec::new();
    
    for comp in comps {
        if comp.label().contains("coretemp") {
            found_comps.push(comp);
        }
    }

    return found_comps;
}

#[instrument(level = "debug", name = "print_comps")]
fn print_comps(comps: Vec<&Component>) {
    for comp in comps.iter() {
        trace!("{}", comp.label())
    }
}

fn apply_temps_intel(cores: &Vec<Component>, cpu_struct: &mut cpu::Cpu) {
    for core in cores {
        if core.label().to_lowercase().contains("package id") {
            if let Some(temp) = core.temperature() {
                cpu_struct.temperature = temp
            }
            continue;
        }
        let core_digits: String = core.label().chars().skip_while(|c| !c.is_ascii_digit()).take_while(|c| c.is_ascii_digit()).collect();
        let core_id: u16 = match core_digits.trim().parse() {
            Ok(id) => id,
            Err(e) => {
                warn!("Error parsing core id: {}", e);
                continue;
            }
        };

        if let Some(topology) = cpu_struct.topology.as_ref() {
            let cpu_indexes = match topology.get(&core_id) {
                Some(i) => i,
                None => {
                    warn!("Error fetching cpu indexes for core_id: {}", core_id);
                    continue;
                }
            };

            for index in cpu_indexes.iter() {
                cpu_struct.cores[index.clone() as usize].temp = match core.temperature() {
                    Some(t) => t,
                    None => {
                        warn!("Failed to get temperature for core {}", core_id);
                        continue;
                    }
                }
            };

    }
}
}