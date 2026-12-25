use crate::systeminfo::cpu::{self, Manufacturer};
use crossterm::event::read;
use std::collections::HashMap;
use std::fs::read_to_string;
use std::hash::Hash;
use std::vec::Vec;
use tracing::{instrument, trace, warn};

// so the idea is to have an 2D Grid,
// the x coordinate shall be the core
// the y coordinate will be the available threads on  (logical CPU)
// we retrieve it using dark, linux magic

// TODO: Finish topology.rs, using the grid type, and taking mutable borrows of cpucores vector, and assign temperature based on the core

#[instrument(level = "warn", name = "get_cpu_topology")]
pub fn get_topology(n_cpus: u16, manu: &Manufacturer) -> HashMap<u16, Vec<u16>>
{
    let cores_to_do: Vec<String> = (0..n_cpus).map(|i| get_unit_id(i, manu)).collect();

    let mut map: HashMap<u16, Vec<u16>> = HashMap::new();

    for (i, core_unit_id_path) in cores_to_do.iter().enumerate() {
        let unit_id_str = match read_to_string(core_unit_id_path) {
            Ok(s) => s,
            Err(e) => {
                warn!("Unable to read ID for core {}: {}", i, e);
                continue;
            }
        };

        let unit_id: u16 = match unit_id_str.trim().parse() {
            Ok(n) => n,
            Err(e) => {
                warn!("Unable to parse ID for core{}: {}", i, e);
                continue;
            }
        };

        trace!("CPU: {} is at core {}", i, unit_id);
   
        map.entry(unit_id).or_insert_with(Vec::new).push(i as u16);
   
    }

    trace!("Mapped cores {:?}", map);

    return map
}

pub fn get_unit_id(cpu_id: u16, manu: &Manufacturer) -> String {
    let base_path = format!("/sys/devices/system/cpu/cpu{}/topology", cpu_id);

    let unit_id = match manu {
        Manufacturer::Amd => format!("{}/die_id", &base_path),
        Manufacturer::Intel => format!("{}/core_id", &base_path),
    };

    return unit_id;
}
