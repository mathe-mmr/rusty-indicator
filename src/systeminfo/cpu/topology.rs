use crate::systeminfo::cpu::{self, LogicCpu, Manufacturer};
use grid::Grid;
use std::collections::HashMap;
use sysinfo::Cpu;

pub fn get_topology(
    n_cpu: u16,
    manu: &Manufacturer,
    cpus: Box<[LogicCpu]>,
) -> HashMap<u16, Box<[LogicCpu]>> {
    let mut cpu_with_topology = HashMap::from([(0 as u16, cpus)]);

    return cpu_with_topology;
}

struct CpuUnitPath {
    pub id_path: String,
    pub cpus_unit_path: String,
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
            }
            Manufacturer::Intel => {
                id_path = format!("{}/core_id", base_string);
                cpus_unit_path = format!("{}/core_cpus_list", base_string);
            }
        }

        return Self {
            id_path,
            cpus_unit_path,
        };
    }
}
