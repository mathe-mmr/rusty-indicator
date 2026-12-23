use crate::systeminfo::cpu::{self, Manufacturer};
use std::collections::HashMap;
use std::vec::Vec;

// so the idea is to have an 2D Grid,
// the x coordinate shall be the core
// the y coordinate will be the available threads on  (logical CPU)
// we retrieve it using dark, linux magic

// TODO: Finish topology.rs, using the grid type, and taking mutable borrows of cpucores vector, and assign temperature based on the core


fn get_topology(n_cpus: u16, manu: &Manufacturer) -> HashMap<u16, Vec<u16>> {
    
}


struct CpuUnitFile {
    unit_id: String,
    unit_list: String
}

impl CpuUnitFile {
    pub fn new(cpu_id: u16, manu: &Manufacturer) -> Self {
        let base_path = format!("/sys/devices/system/cpu/cpu{}/topology", cpu_id);
        
        let (unit_id, unit_list) = match manu {
            Manufacturer::Amd => (format!("{}/die_id", &base_path), format!("{}/die_cpus", &base_path)),
            Manufacturer::Intel => (format!("{}/core_id", &base_path), format!("{}/core_cpus", &base_path))
        };

        return Self {
            unit_id,
            unit_list
        }
    }
}