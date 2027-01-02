use crate::systeminfo::cpu::{Cpu, LogicCpu};
use crate::systeminfo::memory::Memory;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::{
    DefaultTerminal, Frame,
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style, Stylize},
    symbols::border,
    text::{Line, Text},
    widgets::{Block, Padding, Paragraph, Widget},
};
use sysinfo::System;
use std::fmt::write;
use std::vec;
use std::{
    fmt::Write,
    io,
    option::{
        self,
        Option::{self, None, Some},
    },
    string,
};
use tokio_util::bytes::buf;
use tracing::{instrument, warn};
use bytesize::ByteSize;
use ringbuffer::{AllocRingBuffer, RingBuffer};

#[derive(Debug)]
pub struct MemoryView {
    swap: Option<MemoryData>,
    ram: Option<MemoryData>,
}

#[derive(Debug)]
struct MemoryData {
    memory_available: ByteSize,
    total_memory: ByteSize,
    memory_available_percent: f64,
    memory_history: AllocRingBuffer<f64>
}

impl MemoryData {
    pub fn new(mem: &Memory) -> Self {
        let memory_available = ByteSize::b(mem.available_memory());
        let total_memory = ByteSize::b(mem.total_memory());
        let memory_available_percent = mem.percent_available();

        let mut memory_history: AllocRingBuffer<f64> = AllocRingBuffer::new(20);

        memory_history.enqueue(memory_available_percent);

        return Self {
            memory_available,
            total_memory,
            memory_available_percent,
            memory_history
        };
    }
    
    pub fn update(&mut self, mem: &Memory) {
        self.memory_available = ByteSize::b(mem.available_memory());
        self.memory_available_percent = mem.percent_available();

        self.memory_history.enqueue(self.memory_available_percent);
    }

    pub fn memory_available(&self) -> ByteSize {
        return self.memory_available;
    }

    pub fn memory_unavailable(&self) -> ByteSize {
        return self.total_memory - self.memory_available;
    }

    pub fn percent_unavailable(&self) -> f64 {
        return 100.0 - self.memory_available_percent;
    }

    pub fn total_memory(&self) -> ByteSize {
        return self.total_memory;
    }

    pub fn percent_available(&self) -> f64 {
        return self.memory_available_percent;
    }

    pub fn memory_history(&self) -> Vec<f64> {
        self.memory_history.to_vec()
    }
}

impl MemoryView {
    pub fn new(ram_mem: Option<&Memory>, swap_mem: Option<&Memory>) -> Self {
        let ram: Option<MemoryData> = match ram_mem {
            Some(r) => Some(MemoryData::new(r)),
            None => None,
        };

        let swap: Option<MemoryData> = match swap_mem {
            Some(s) => Some(MemoryData::new(s)),
            None => None,
        };

        return Self { ram, swap };
    }

    pub fn update(&mut self, ram_mem: Option<&Memory>, swap_mem: Option<&Memory>) {
        if let Some(ram) = self.ram.as_mut() {
            if let Some(ram_mem) = ram_mem {
                ram.update(ram_mem);
            }
        }

        if let Some(swap) = self.swap.as_mut() {
            if let Some(swap_mem) = swap_mem {
                swap.update(swap_mem);
            }
        }
    }
}

impl Widget for &MemoryView {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let mut swap_string = String::new();

        let mem_string: String = match &self.ram {
            Some(m) => {
                let mut mem_s_inner = String::new();
                match write!(
                    mem_s_inner,
                    "RAM: {}/{} - {:.2}% - {:?}",
                    m.memory_unavailable(),
                    m.total_memory(),
                    m.percent_unavailable(),
                    m.memory_history(),
                ) {
                    Ok(()) => (),
                    Err(e) => {
                        warn!("Failed to write ram string:{}", e);
                        mem_s_inner = String::from("RAM: ??/?? - ?%");
                    }
                }
                mem_s_inner
            }

            None => String::from("RAM: ??/?? - ?%"),
        };

        let swap_string: String = match &self.swap {
            Some(s) => {
                let mut swap_string = String::new();
                match write!(swap_string, "SWAP: {}/{} - {:.2}%, {:?}", s.memory_available(), s.total_memory(), s.percent_unavailable(), s.memory_history()) {
                    Ok(()) => (),
                    Err(e) => {
                        warn!("Failed to write swap string: {}", e);
                        swap_string = String::from("SWAP: ??/?? - ?%")
                    }
                }


                swap_string
            },
            None => String::from("SWAP: ??/?? - ?%")
        };

        let lines = vec![Line::from(mem_string), Line::from(swap_string)];

        let paragraph = Paragraph::new(lines)
        .block(Block::default().title("Memory"));

        paragraph.render(area, buf);

    }
}
