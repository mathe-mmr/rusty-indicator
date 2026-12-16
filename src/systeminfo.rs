pub struct SystemInfo {
    cpu_cores: Vec<CpuCore>,
    swap: Memory,
    ram: Memory,
}

struct CpuCore {
    pub usage: u8,
    pub temp: f
}

struct Memory {
    pub available_memory: u64, 
    pub total_memory: u64,
}

impl Memory {
    pub fn new(available_memory: u64, total_memory: u64) -> Self {
        return Self {
            available_memory,
            total_memory
        }
    }
    pub fn unavailable_memory(&self) -> u64 {
        let unavailable_memory: u64 = self.total_memory - self.available_memory;
        return unavailable_memory
    }
    pub fn percent_available(&self) -> f64 {
        let percent_available: f64 = (self.available_memory / self.total_memory) * 100; 
        return percent_available
    }
    pub fn percent_unavailable(&self) -> f64 {
        let unavailable_percent: f64 = (self.unavailable_memory() / self.total_memory) * 100;
        return unavailable_percent
    }
}