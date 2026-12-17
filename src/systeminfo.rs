use std::fmt::Write;
use tracing::{instrument, warn};

mod cpu;
mod memory;

pub struct SystemInfo {
    pub cpu: cpu::Cpu,
    pub gpu: cpu::Cpu,
    pub swap: memory::Memory,
    pub ram: memory::Memory,
}

impl SystemInfo {

}
