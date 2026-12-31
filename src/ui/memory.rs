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
}

impl MemoryData {
    pub fn new(mem: &Memory) -> Self {
        let memory_available = ByteSize::b(mem.available_memory());
        let total_memory = ByteSize::b(mem.total_memory());
        let memory_available_percent = mem.percent_available();

        return Self {
            memory_available,
            total_memory,
            memory_available_percent,
        };
    }
    pub fn update(&mut self, mem: &Memory) {
        self.memory_available = ByteSize::b(mem.available_memory());
        self.memory_available_percent = mem.percent_available();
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
        let mut mem_string = String::new();
        let mut swap_string = String::new();

        match &self.ram {
            Some(m) => {
                match write!(
                    mem_string,
                    "RAM: {}/{} - {:.2}%",
                    m.memory_unavailable(),
                    m.total_memory(),
                    m.percent_unavailable()
                ) {
                    Ok(()) => (),
                    Err(e) => {
                        warn!("Failed to write ram string:{}", e);
                        mem_string = String::from("RAM: ??/?? - ?%");
                    }
                }
            }

            None => mem_string = String::from("RAM: ??/?? - ?%"),
        };

        let lines = vec![Line::from(mem_string)];

        let paragraph = Paragraph::new(lines)
        .block(Block::default().title("Multi-line"));

        paragraph.render(area, buf);

    }
}
