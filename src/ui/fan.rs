use std::f64::consts::TAU;

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Color,
    symbols::Marker,
    widgets::{
        Block, Widget,
        canvas::{Canvas, Circle, Context, Points},
    },
};

/// Fastest on-screen speed in scaled mode (revolutions per second).
const MAX_VISUAL_RPS: f64 = 3.5;

#[derive(Debug)]
pub struct FanWidget {
    chip: String,
    label: String,
    /// Latest sensor reading.
    target_rpm: f64,
    /// Speed being animated, easing toward the reading.
    rpm: f64,
    angle: f64,
    /// Angle covered during the last frame, used for motion blur.
    sweep: f64,
    blades: u8,
    true_speed: bool,
    aspect: f64
}

impl FanWidget {
    pub fn new(chip: &str, label: &str, aspect: f64) -> Self {
        Self {
            chip: chip.to_owned(),
            label: label.to_owned(),
            target_rpm: 0.0,
            rpm: 0.0,
            angle: 0.0,
            sweep: 0.0,
            blades: 3,
            true_speed: false,
            aspect
        }
    }

    pub fn is_for(&self, chip: &str, label: &str) -> bool {
        self.chip == chip && self.label == label
    }

    pub fn is_moving(&self) -> bool {
        self.rpm > 0.0 || self.target_rpm > 0.0
    }

    pub fn set_rpm(&mut self, rpm: f64) {
        self.target_rpm = rpm.max(0.0);
    }

    pub fn set_aspect(&mut self, aspect: f64) {
        self.aspect = aspect;
    }

    pub fn toggle_true_speed(&mut self) {
        self.true_speed = !self.true_speed;
    }

    /// Revolutions per second as drawn.
    ///
    /// A terminal can't show thousands of RPM: blades would appear to stall or
    /// run backwards (the wagon-wheel effect). Scaled mode compresses the range
    /// so faster RPM always looks faster.
    fn visual_rps(&self) -> f64 {
        if self.true_speed {
            self.rpm / 60.0
        } else {
            MAX_VISUAL_RPS * (1.0 - (-self.rpm / 1500.0).exp())
        }
    }

    pub fn update(&mut self, dt: f64) {
        // Motor inertia: ease toward the target.
        self.rpm += (self.target_rpm - self.rpm) * (1.0 - (-dt / 0.8).exp());
        if (self.target_rpm - self.rpm).abs() < 1.0 {
            self.rpm = self.target_rpm;
        }
        self.sweep = self.visual_rps() * TAU * dt;
        self.angle = (self.angle + self.sweep) % TAU;
    }
}

/// Is the polar point (r, theta) inside a blade? `r` is 0..1.
fn in_blade(r: f64, theta: f64, rotation: f64, blades: u8) -> bool {
    if !(0.16..=0.88).contains(&r) {
        return false;
    }
    let t = (r - 0.16) / 0.72; // 0 at root, 1 at tip
    let period = TAU / f64::from(blades);
    let curve = 0.55 * t * t; // swept-back shape
    // Fraction of the period this blade fills: narrow root, wide middle, round tip.
    let fill = 0.22 + 0.34 * (t * std::f64::consts::PI * 0.85).sin();
    // Rotation is clockwise on screen, so blades advance toward negative theta.
    let local = (theta + rotation - curve).rem_euclid(period);
    local < period * fill
}

fn draw_fan(ctx: &mut Context, fan: &FanWidget, half_x: f64, half_y: f64, dots: (u16, u16)) {
    // Sample every braille dot and measure how long a blade covered it
    // during this frame.
    let samples = ((fan.sweep / 0.04).ceil() as usize).clamp(1, 32);
    let sweep = fan.sweep.min(TAU); // past one turn it's a solid disc anyway
    let mut layers: [Vec<(f64, f64)>; 3] = Default::default();

    for j in 0..dots.1 {
        let y = half_y - (f64::from(j) + 0.5) / f64::from(dots.1) * 2.0 * half_y;
        for i in 0..dots.0 {
            let x = (f64::from(i) + 0.5) / f64::from(dots.0) * 2.0 * half_x - half_x;
            let (r, theta) = (x.hypot(y), y.atan2(x));
            let hits = (0..samples)
                .filter(|&s| {
                    let back = sweep * s as f64 / samples as f64;
                    in_blade(r, theta, fan.angle - back, fan.blades)
                })
                .count();
            let cover = hits as f64 / samples as f64;
            if cover > 0.7 {
                layers[2].push((x, y));
            } else if cover > 0.35 {
                layers[1].push((x, y));
            } else if cover > 0.0 && (i + j) % 2 == 0 {
                layers[0].push((x, y)); // dithered faint trail
            }
        }
    }

    // Braille cells hold one colour each, so paint faint to bright.
    for (points, color) in layers
        .iter()
        .zip([Color::DarkGray, Color::Blue, Color::Cyan])
    {
        ctx.draw(&Points::new(points, color));
    }
    ctx.layer();
    for radius in [0.96, 0.94] {
        ctx.draw(&Circle {
            x: 0.0,
            y: 0.0,
            radius,
            color: Color::Gray,
        });
    }
    for k in 0..=6 {
        ctx.draw(&Circle {
            x: 0.0,
            y: 0.0,
            radius: f64::from(k) * 0.02,
            color: Color::White,
        });
    }
}

/// The fan panel. Implemented on `&FanWidget` so drawing doesn't consume the state.
impl Widget for &FanWidget {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let title = format!(" {} · {:.0} RPM ", self.label, self.target_rpm);
        let block = Block::bordered().title(title);
        let inner = block.inner(area);

        // A braille cell is 2x4 dots; matching bounds to dots keeps the fan round.
        let dots = (inner.width * 2, inner.height * 4);

        let height = f64::from(dots.1) * self.aspect;
        let short = f64::from(dots.0).min(height).max(1.0);
        let half_x = f64::from(dots.0) / short;
        let half_y = f64::from(height) / short;

        Canvas::default()
            .block(block)
            .marker(Marker::Braille)
            .x_bounds([-half_x, half_x])
            .y_bounds([-half_y, half_y])
            .paint(|ctx| draw_fan(ctx, self, half_x, half_y, dots))
            .render(area, buf);
    }
}