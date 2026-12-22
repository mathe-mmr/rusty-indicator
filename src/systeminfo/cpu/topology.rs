use grid::Grid;
use crate::systeminfo::cpu::Manufacturer;

#[derive(Debug)]
pub struct Topology {
    topology: Grid<u16>
}

impl Topology {
    pub fn new(n_cpu: &u16, manu: &Manufacturer) -> Self {
        let mut cpus_to_do: Vec<Option<String>> = (0..n_cpu).map(|i| Some(format!("/sys/devices/system/cpu/cpu{i}/topology"))).collect();

        for cpu_topology_path_outer in &mut cpus_to_do {
            if let Some(cpu_topology_path) = cpu_topology_path_outer {

            }
        }
    }
}
