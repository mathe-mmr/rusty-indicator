use std::option::Option;
use std::{collections::HashMap, fmt::Write};
use sysinfo::{Component, Components};
use tracing::{debug, instrument, warn, trace};

use crate::{
    utils::percent_string,
};

mod topology;

#[derive(Debug)]
pub struct Cpu {
    pub cores: Box<[LogicCpu]>, // * I dont feel comfortable having something that can grow.
    pub frequency: u64,
    temperature: f32,
    usage: f32,
    manufacturer: Option<Manufacturer>,
    topology: Option<HashMap<u16, Vec<u16>>>,
}

impl Cpu {
    pub fn new(num_cores: u8, cpu_name: &str) -> Self {
        let mut cpu_core_vec: Vec<LogicCpu> = Vec::new();
        for core in 0..num_cores {
            cpu_core_vec.push(LogicCpu::new(0.0, 0.0, 0));
        }
        let cpu_core_box = cpu_core_vec.into_boxed_slice();

        let manufacturer = Manufacturer::new_from_str(cpu_name);

        let topology: Option<HashMap<u16, Vec<u16>>>;

        if let Some(manu) = &manufacturer {
            topology = Some(topology::get_topology(num_cores as u16, manu));
        } else {
            topology = None
        }
        return Self {
            cores: cpu_core_box,
            frequency: 0,
            temperature: 0.0,
            usage: 0.0,
            manufacturer,
            topology,
        };
    }

    #[instrument(level = "warn", name = "get_cpu_usage_string")]
    pub fn get_cpu_usage_string(&self) -> String {
        let mut cpu_usg_string = String::new(); // * The idea is to make a string, and append each core to it

        for (i, core) in self.cores.iter().enumerate() {
            let mut core_string = String::new(); // * We will be making an string for each core, and push it to the main one
            // * Also disposes of it nicely, as the main string eats this one!

            let usg_percent_string = percent_string(core.usage);
            match write!(
                &mut core_string,
                "Core {}: {} @ {} |",
                i,
                usg_percent_string,
                core.temp_string()
            ) {
                Ok(()) => (),
                Err(e) => {
                    warn!(
                        "Failed to push string for Core {}: {}. Using fallback string",
                        i, e
                    );
                    cpu_usg_string.push_str("Core ??: ??% @ ??°C");
                }
            }

            cpu_usg_string.push_str(&core_string);
        }
        return cpu_usg_string;
    }

    #[instrument(name = "update_cpu_temperature", level = "warn", skip(self))]
    pub fn update_temperature(&mut self, comps: &Components) {
        if let Some(manu) = &self.manufacturer {
            let (c_units, c_temp_comp) = manu.get_manufacturer_components(comps);

            'outer: {
                if let Some(cpu_temp) = c_temp_comp {
                    self.temperature = match cpu_temp.temperature() {
                        Some(t) => t,
                        None => {
                            warn!("Failed to get general cpu temperature");
                            break 'outer;
                        }
                    }
                }
            }

            let prefix = manu.get_unit_prefix();

            for cpu_unit in c_units {
                let unit_label_no_name = match cpu_unit
                    .label()
                    .to_lowercase()
                    .trim_start()
                    .split_once(char::is_whitespace)
                    .map(|(_, rest)| rest.trim_start())
                {
                    Some(s) => s,
                    None => {
                        warn!(
                            "Component: {}. Failed to get unit label without name",
                            cpu_unit.label()
                        );
                        continue;
                    }
                }.to_owned();

                let unit_id: u16 = match unit_label_no_name.trim().strip_prefix(prefix).and_then(|unit_num| unit_num.trim().parse().ok()) {
                    Some(id) => id,
                    None => {
                        warn!("Component:{}. Failed to get unit_id.", cpu_unit.label());
                        debug!("Attempted to parse: {}", unit_label_no_name);
                        continue;
                    }
                };

                trace!("Component: {} mapped to unit_id: {}", cpu_unit.label(), unit_id);

                if let Some(top) = &self.topology {
                    if let Some(unit_cpus) = top.get(&unit_id) {
                        for cpu in unit_cpus {
                            let temp = match cpu_unit.temperature() {                       Some(t) => t,
                                None => {
                                    warn!("Failed to get temperature for cpu unit: {}", unit_id);
                                    continue;
                                }
                            };
                            self.cores[cpu.to_owned() as usize].update(None, Some(temp), None);
                        }
                    };
                }
            }
        }
    }

    pub fn manufacturer(&self) -> &Option<Manufacturer> {
        return &self.manufacturer;
    }

    pub fn update(&mut self, temperature: Option<f32>, usage: Option<f32>, frequency: Option<u64>) {
        if let Some(temp) = temperature {
            self.temperature = temp
        }
        if let Some(usg) = usage {
            self.usage = usg;
        } 
        if let Some(freq) = frequency {
            self.frequency = freq;
        }
    }

    pub fn calculate_frequency(&mut self) {
        let mut cpu_frequencies: Vec<u64> = Vec::new();
        for cpu in self.cores.iter() {
            cpu_frequencies.push(cpu.frequency());
        }
        let sum: u64 = cpu_frequencies.iter().sum();

        let avg = sum / cpu_frequencies.len() as u64;

        self.frequency = avg;
    }

    pub fn frequency(&self) -> u64 {
        return self.frequency;
    }

    pub fn usage(&self) -> f32 {
        return self.usage;
    }

    pub fn temperature(&self) -> f32 {
        return self.temperature;
    }
}

#[derive(Debug)]
pub struct LogicCpu {
    usage: f32,
    temp: f32,
    frequency: u64,
}

impl LogicCpu {
    pub fn new(usage: f32, temp: f32, frequency: u64) -> Self {
        Self { usage, temp, frequency}
    }

    pub fn update(&mut self, usage: Option<f32>, temp: Option<f32>, frequency: Option<u64>) {
        if let Some(usg) = usage {
            self.usage = usg
        }
        if let Some(temp_inner) = temp {
            self.temp = temp_inner
        }
        if let Some(frequency) = frequency{
            self.frequency = frequency
        }
     }

    #[instrument(level = "warn", name = "temp_string_function")]
    pub fn temp_string(&self) -> String {
        let mut temp_string = String::new();
        match write!(&mut temp_string, "{}°C", self.temp) {
            Ok(()) => {
                return temp_string;
            }
            Err(e) => {
                warn!(
                    "Error writing temperature string: {}. Returning fallback string",
                    e
                );
                return String::from("??°C");
            }
        };
    }

    pub fn usage(&self) -> f32 {
        return self.usage
    }

    pub fn temperature(&self) -> f32 {
        return self.temp
    }

    pub fn frequency(&self) -> u64 {
        return self.frequency
    }
}

#[derive(Debug)]
pub enum Manufacturer {
    Amd,
    Intel,
}

impl Manufacturer {
    #[instrument(name = "manufacturer_from_str", level = "warn")]
    pub fn new_from_str(cpu_name: &str) -> Option<Self> {
        let cpu_name = cpu_name.to_lowercase();
        let manufacturer: Option<Self> = match cpu_name {
            s if s.contains("amd") => Some(Self::Amd),
            s if s.contains("intel") => Some(Self::Intel),
            _ => {
                warn!("Failed to get manufacturer");
                None
            }
        };

        return manufacturer;
    }
    pub fn get_manufacturer_components<'a>(
        &self,
        comps: &'a Components,
    ) -> (Vec<&'a Component>, Option<&'a Component>) {
        let mut manu_comp: Vec<&'a Component> = comps
            .iter()
            .filter(|comp| {
                let label = comp.label().to_lowercase();
                match self {
                    Self::Amd => label.contains("k10temp") || label.contains("zenpower"),
                    Self::Intel => label.contains("coretemp"),
                }
            })
            .collect();

        let package_comp: Option<&'a Component> = manu_comp
            .iter()
            .position(|comp| {
                let label = comp.label().to_lowercase();
                match self {
                    Self::Amd => label.contains("tctl"),
                    Self::Intel => label.contains("package id"),
                }
            })
            .map(|idx| manu_comp.remove(idx));

        return (manu_comp, package_comp);
    }
    pub fn get_unit_prefix(&self) -> &str {
        let prefix: &str = match self {
            Self::Amd => "tccd",
            Self::Intel => "core",
        };
        return prefix;
    }
}
