use crate::systeminfo::memory::Memory;

struct MemoryView {
    memory_available: u64,
    total_memory: u64,
    swap_available: u64,
    total_swap: u64, 
    memory_available_percent: f64,
    swap_available_percent: f64
}
 
impl MemoryView {
    pub fn new(memory: &Memory, swap: &Memory) -> Self {
        let memory_available = memory.available_memory();
        let total_memory = memory.total_memory();
        let swap_available = swap.total_memory();
        let total_swap = swap.total_memory();
        let memory_available_percent = memory.percent_available();
        let swap_available_percent = swap.percent_available();

        return Self {
            memory_available,
            total_memory,
            swap_available,
            total_swap,
            memory_available_percent,
            swap_available_percent
        }
    }

    pub fn update(&mut self, memory: &Memory, swap: &Memory) {
        self.memory_available = memory.available_memory();
        self.swap_available = swap.available_memory();

        self.memory_available_percent = memory.percent_available();
        self.swap_available_percent = swap.percent_available();
    }

}