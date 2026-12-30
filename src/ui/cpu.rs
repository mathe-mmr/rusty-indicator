use std::io;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::{
    DefaultTerminal, Frame, buffer::Buffer, layout::Rect, style::{Color, Style, Stylize}, symbols::border, text::{Line, Text}, widgets::{Block, Padding, Paragraph, Widget},
};
use tokio_util::bytes::buf;
use tracing::{instrument, warn};
use crate::systeminfo::cpu::{LogicCpu, Cpu};
use std::fmt::Write;

#[derive(Debug)]
pub struct CpuView {
    pub units: Vec<LogicCpuView>, // * I dont feel comfortable having something that can grow.
    pub frequency: u64,
    pub temperature: f32,
    pub usage: f32,
}

impl CpuView {
    pub fn new_from_cpu_struct(cpu: &Cpu) -> Self {
        let units: Vec<LogicCpuView> = cpu.cores.iter().enumerate().map(|(i, c)| LogicCpuView {
            core_num: i as u16,
            usage: c.usage(),
            temperature: c.temperature()
        }).collect();

        let frequency = cpu.frequency();
        let temperature = cpu.temperature();
        let usage = cpu.usage();

        return Self {
            units,
            frequency,
            temperature,
            usage
        };
    }   
}

#[derive(Debug)]
pub struct LogicCpuView {
    core_num: u16, // * I HATE WASTING A BYTE\
    usage: f32,
    temperature: f32
}

impl LogicCpuView {
    pub fn new(cpu: &LogicCpu, id: u16) -> Self {
        return Self {
            core_num: id,
            usage: cpu.usage(),
            temperature: cpu.temperature()
        }
    }
    pub fn new_dummy() -> Self {
        return Self {
            core_num: 0,
            usage: 0.0,
            temperature: 67.0
        }
    }    
    pub fn update(&mut self, cpu: &LogicCpu) {
        self.usage = cpu.usage();
        self.temperature = cpu.temperature();
    }
}

impl Widget for &LogicCpuView {
    #[instrument(name = "logic_cpu_view_render", level = "warn")]
    fn render(self, area: Rect, buf: &mut Buffer) {
        let mut cpu_id: String = String::new();

        match write!(cpu_id, "CPU ID: {}", self.core_num) {
            Ok(()) => (),
            Err(e) => {
                warn!("Failed to write CPU ID to string: {}", e);
                cpu_id = String::from("CPU ID: X");
            }
        };

        let block = Block::new().title(cpu_id).padding(Padding::uniform(1));

        let inner_area = block.inner(area);

        block.render(area, buf);
    }
}