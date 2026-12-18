use core::num;
use std::fmt::Write;
use tracing::{instrument, warn};

use crate::systeminfo::cpu;

pub struct Cpu {
    pub cores: Box<[CpuCore]>, // * I dont feel comfortable having something that can grow.
    pub frequency: usize
}

impl Cpu {
    pub fn new(num_cores: u8) -> Self {
        let mut cpu_core_vec: Vec<CpuCore> = Vec::new();
        for core in 0..num_cores {
            cpu_core_vec.push(CpuCore::new(0.0, 0.0));
        };
        let cpu_core_box = cpu_core_vec.into_boxed_slice();
        return Self {
            cores: cpu_core_box, 
            frequency: 0
        }
    }
}

#[derive(Debug)]
pub struct CpuCore {
    pub usage: f32,
    pub temp: f64
}

impl CpuCore {
    pub fn new(usage: f32, temp: f64) -> Self {
        Self {
            usage,
            temp
        }
    }

    pub fn update(&mut self, usage: f32, temp: f64) {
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
