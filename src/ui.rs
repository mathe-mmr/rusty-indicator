use std::io;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Stylize,
    symbols::border,
    text::{Line, Text},
    widgets::{Block, Paragraph, Widget},
    DefaultTerminal, Frame,
};
use crate::systeminfo::cpu::LogicCpu;

pub struct Ui {
}

impl Ui{
    pub fn new() -> Self {
        Self {}
    }
}

impl Widget for &Ui {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let block = Block::bordered().title("hi");
        Paragraph::new("hellllooooo").block(block).render(area, buf);
    }
}

//struct LogicCpuWidget {

//}