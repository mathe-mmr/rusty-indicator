use std::{
    io,
    time::{Duration, Instant},
    option::{self, Option::{self, Some, None}}
};

use ratatui::{
    DefaultTerminal,
    buffer::Buffer,
    crossterm::event::{self, Event, KeyCode, KeyEventKind},
    layout::{Constraint, Layout, Rect},
    widgets::Widget,
};
use tokio::sync::watch;

pub mod cpu;
mod fan;

use fan::FanWidget;

/// Frame time while something is animating (~60 fps).
const ANIMATION_FRAME: Duration = Duration::from_millis(16);
/// How often to wake up when nothing is moving.
const IDLE_FRAME: Duration = Duration::from_millis(250);

/// Plain copy of one sensor reading, sent from the writer task to the UI.
pub struct FanReading {
    pub chip: String,
    pub label: String,
    pub rpm: f64,
}

struct Dashboard {
    fan_rx: watch::Receiver<Vec<FanReading>>,
    /// Lives across frames: it holds each fan's angle and momentum.
    fans: Vec<FanWidget>,
    cpu_rx: Option<watch::Receiver<cpu::CpuView>>,
}

pub struct Ui {
    dashboard: Dashboard,
    terminal: DefaultTerminal
}

impl Ui {
    pub fn new(fan_rx: watch::Receiver<Vec<FanReading>>, cpu_rx: Option<watch::Receiver<cpu::CpuView>>, terminal: DefaultTerminal) -> Self {
 
        let dashboard = Dashboard {
            fan_rx,
            fans: Vec::new(),
            cpu_rx
        };
 
        Self {
            dashboard,
            terminal
        }
    }

    pub fn run(&mut self) -> io::Result<()> {
        let mut last = Instant::now();
        loop {
            let now = Instant::now();
            let dt = now.duration_since(last).as_secs_f64().min(0.1);
            last = now;

            self.pull_data();
            self.animate(dt);
            self.terminal.draw(|frame| frame.render_widget(&self.dashboard, frame.area()))?;

            let frame_time = if self.dashboard.fans.iter().any(FanWidget::is_moving) {
                ANIMATION_FRAME
            } else {
                IDLE_FRAME
            };
            // Wait for input, but only until the next frame is due.
            if event::poll(frame_time.saturating_sub(now.elapsed()))? {
                if let Event::Key(key) = event::read()? {
                    if key.kind == KeyEventKind::Press {
                        match key.code {
                            KeyCode::Char('q') => return Ok(()),
                            KeyCode::Char('t') => {
                                self.dashboard.fans.iter_mut().for_each(FanWidget::toggle_true_speed)
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
    }

    /// Takes new data only when a writer has sent some. Never blocks.
    /// Each source has its own channel, so each can update at its own rate.
    fn pull_data(&mut self) {
        if self.dashboard.fan_rx.has_changed().unwrap_or(false) {
            let readings = self.dashboard.fan_rx.borrow_and_update();
            let mut old = std::mem::take(&mut self.dashboard.fans);
            self.dashboard.fans = readings
                .iter()
                .map(|r| {
                    // Reuse the existing widget so the animation doesn't restart.
                    let mut widget = match old.iter().position(|f| f.is_for(&r.chip, &r.label)) {
                        Some(i) => old.swap_remove(i),
                        None => FanWidget::new(&r.chip, &r.label),
                    };
                    widget.set_rpm(r.rpm);
                    widget
                })
                .collect();
        }
    }

    fn animate(&mut self, dt: f64) {
        for fan in &mut self.dashboard.fans {
            fan.update(dt);
        }
    }
}

impl Widget for &Dashboard {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let fan_height = if self.fans.is_empty() { 0 } else { 50 };
        let [cpu_area, fan_area] = Layout::vertical([
            Constraint::Min(0),
            Constraint::Percentage(fan_height),
        ])
        .areas(area);
            
        if let Some(cpu_rx) = &self.cpu_rx {
            let cpu_view = cpu_rx.borrow();
            if let Some(cpu_view_unit ) = cpu_view.units.get(1) {
                cpu_view_unit.render(cpu_area, buf);
            }}

        let columns = Layout::horizontal(vec![Constraint::Fill(1); self.fans.len()]).split(fan_area);
        for (fan, column) in self.fans.iter().zip(columns.iter()) {
            fan.render(*column, buf);
        }
    }
}