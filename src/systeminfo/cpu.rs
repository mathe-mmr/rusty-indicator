use std::fmt::Write;
use tracing::{instrument, warn};

pub struct Cpu {
    pub cores: Vec<CpuCore>,
    pub frequency: usize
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
    
    pub fn update(&mut self, usage: f64, temp: f64) {
        self.usage = usage;
        self.temp = temp;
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
