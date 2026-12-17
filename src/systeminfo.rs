use std::fmt::Write;
use tracing::{instrument, warn};

pub struct SystemInfo {
    cpu_cores: Vec<CpuCore>,
    swap: Memory,
    ram: Memory,
}

#[derive(Debug)]
struct CpuCore {
    pub usage: f64,
    pub temp: f64
}

impl CpuCore {
    pub fn new(usage: f64, temp: f64) -> Self {
        Self {
            usage,
            temp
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
                warn!("Error writing temperature string: {}. Returning fallback string", e);
                return String::from("??°C");
            }
        };
    }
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
        let percent_available: f64 = (self.available_memory as f64 / self.total_memory as f64) * 100.0; 
        return percent_available
    }
    pub fn percent_unavailable(&self) -> f64 {
        let unavailable_percent: f64 = (self.unavailable_memory() as f64 / self.total_memory as f64) * 100.0;
        return unavailable_percent
    }
}