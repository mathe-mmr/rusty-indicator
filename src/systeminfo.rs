use std::fmt::Write;
use tracing::{instrument, warn};

mod cpu;
mod memory;

pub struct SystemInfo {
    cpu: cpu::Cpu,
    swap: memory::Memory,
    ram: memory::Memory,
}
