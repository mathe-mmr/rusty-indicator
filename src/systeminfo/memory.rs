
pub struct Memory {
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
    
    pub fn update(&mut self, available_memory: u64, total_memory: u64) {
        self.available_memory = available_memory;
        self.total_memory = total_memory;
    }

    pub fn unavailable_memory(&self) -> u64 {
        let unavailable_memory: u64 = self.total_memory - self.available_memory;
        return unavailable_memory
    }

    pub fn percent_available(&self) -> f64 {
        let percent_available: f64 = (self.available_memory as f64 / self.total_memory as f64) * 100.0; 
        return percent_available
    }
    
    pub fn percent_unavailable(&self) -> f64 {
        let unavailable_percent: f64 = (self.unavailable_memory() as f64 / self.total_memory as f64) * 100.0;
        return unavailable_percent
    }
}