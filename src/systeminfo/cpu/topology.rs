use std::collections::HashMap;

use grid::Grid;
use sysinfo::Cpu;
use crate::systeminfo::cpu::{self, Manufacturer, LogicCpu};

    pub fn new(n_cpu: u16, manu: &Manufacturer, cpus: Box<[LogicCpu]>) -> HashMap<u16, Box<[LogicCpu]>> {
        let mut cpus_to_do: Vec<Option<CpuUnitPath>> = (0..n_cpu)

        for cpu_topology_path_outer in cpus_to_do.iter().flatten() {
            
        }
    }

struct CpuUnitPath {
    pub id_path: String,
    pub cpus_unit_path: String
}

impl CpuUnitPath {
    pub fn new(cpu_id: u16, manu: &Manufacturer) -> Self {
        let base_string = format!("/sys/devices/system/cpu/cpu{}/topology", cpu_id);

        let id_path: String;
        let cpus_unit_path: String;

        match manu {
            Manufacturer::Amd => {
                id_path = format!("{}/die_id", base_string);
                cpus_unit_path = format!("{}/die_cpus_list", base_string);
            },
            Manufacturer::Intel => {
                id_path = format!("{}/core_id", base_string);
                cpus_unit_path = format!("{}/core_cpus_list", base_string);
            }
        }

        return Self {
            id_path,
            cpus_unit_path
        }
    }
}
