pub struct SystemInfo {
    cpu_cores: Vec<CpuCore>,
    swap: Memory,
    ram: Memory,
}

struct CpuCore {
    pub usage: u8,
    pub temp: u8
}

struct Memory {
    pub available_memory: u64, 
    pub total_memory: u64,
}

impl Memory {
    pub fn new(available_memory: u64, total_memory: u64) {

    }
}