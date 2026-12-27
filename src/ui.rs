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
use tokio_util::bytes::buf;

//mod cpu;
//mod fan;

pub struct Ui {
}

impl Ui{
    pub fn new() -> Self {
        Self {}
    }
}

impl Widget for &Ui {
    fn render(self, area: Rect, buf: &mut Buffer) {
        //let cpu = cpu::LogicCpuView::new_dummy();

        //cpu.render(area, buf);
    }
    }

