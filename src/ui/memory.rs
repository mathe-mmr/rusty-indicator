use std::option::{self, Option::{self, Some, None}};

use crate::systeminfo::memory::Memory;

pub struct MemoryView {
    swap: Option<MemoryData>,
    ram: Option<MemoryData>,
}
 
struct MemoryData {
    memory_available: u64,
    total_memory: u64,
    memory_available_percent: f64,
}

impl MemoryData {
    pub fn new(mem: &Memory) -> Self {
        let memory_available = mem.available_memory();
        let total_memory = mem.total_memory();
        let memory_available_percent = mem.percent_available();
        
        return Self {
            memory_available,
            total_memory,
            memory_available_percent
        }
    }
    pub fn update(&mut self, mem: &Memory) {
        self.memory_available = mem.available_memory();
        self.memory_available_percent = mem.percent_available();
    }

    pub fn memory_available(&self) -> u64 {
        return self.memory_available
    }
    
    pub fn total_memory(&self) -> u64 {
        return self.total_memory
    }

    pub fn percent_available(&self) -> f64 {
        return self.memory_available_percent
    }
}

impl MemoryView {
    pub fn new(ram_mem: Option<&Memory>, swap_mem: Option<&Memory>) -> Self {
        let ram: Option<MemoryData> = match ram_mem {
            Some(r) => Some(MemoryData::new(r)),
            None => None
        };

        let swap: Option<MemoryData> = match swap_mem {
            Some(s) => Some(MemoryData::new(s)),
            None => None
        };

        return Self {
            ram,
            swap
        }
    }

    pub fn update(&mut self, ram_mem: Option<&Memory>, swap_mem: Option<&Memory>) {
        if let Some(ram) = self.ram.as_mut() {
            if let Some(ram_mem) = ram_mem {
            ram.update(ram_mem);
        }}

        if let Some(swap) = self.swap.as_mut() {
            if let Some(swap_mem) = swap_mem {
                swap.update(swap_mem);
            }
        }

    }

}