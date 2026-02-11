use crate::color::palettes::Palette;
use crate::renderer::braille::BrailleCanvas;
use crate::renderer::buffer::{Cell, FrameBuffer};
use crate::scene::base::SceneBase;
use crate::scene::{RenderMode, Scene};
use crossterm::style::Color;
use rand::Rng;
use std::collections::VecDeque;

const MAX_TRAIL_POINTS: usize = 2000;
const NUM_CURVES: usize = 4;
const TRANSITION_INTERVAL: f64 = 15.0;
const TRANSITION_DURATION: f64 = 3.0;

#[derive(Clone)]
struct CurveParams {
    freq_a: f64,
    freq_b: f64,
    phase_delta: f64,
    damping: f64,
    amp_a: f64,
    amp_b: f64,
}

impl CurveParams {
    fn new(rng: &mut impl Rng) -> Self {
        // Harmonious frequency ratios
        let ratios = [
            (1.0, 1.0),
            (1.0, 2.0),
            (2.0, 3.0),
            (3.0, 4.0),
            (3.0, 5.0),
            (4.0, 5.0),
        ];
        let (a, b) = ratios[rng.gen_range(0..ratios.len())];

        Self {
            freq_a: a,
            freq_b: b,
            phase_delta: rng.gen_range(0.0..std::f64::consts::TAU),
            damping: rng.gen_range(0.05..0.15),
            amp_a: 1.0,
            amp_b: 1.0,
        }
    }

    fn lerp(&self, other: &CurveParams, t: f64) -> CurveParams {
        CurveParams {
            freq_a: self.freq_a + (other.freq_a - self.freq_a) * t,
            freq_b: self.freq_b + (other.freq_b - self.freq_b) * t,
            phase_delta: self.phase_delta + (other.phase_delta - self.phase_delta) * t,
            damping: self.damping + (other.damping - self.damping) * t,
            amp_a: self.amp_a + (other.amp_a - self.amp_a) * t,
            amp_b: self.amp_b + (other.amp_b - self.amp_b) * t,
        }
    }
}

#[derive(Clone)]
struct Point {
    x: f64,
    y: f64,
}

struct Curve {
    current_params: CurveParams,
    target_params: CurveParams,
    trail: VecDeque<Point>,
    time: f64,
    palette_position: f64,
    transition_progress: f64,
    time_since_transition: f64,
}

impl Curve {
    fn new(rng: &mut impl Rng, palette_position: f64) -> Self {
        let params = CurveParams::new(rng);
        Self {
            current_params: params.clone(),
            target_params: params,
            trail: VecDeque::new(),
            time: 0.0,
            palette_position,
            transition_progress: 0.0,
            time_since_transition: 0.0,
        }
    }

    fn update(&mut self, dt: f64, rng: &mut impl Rng) {
        self.time += dt;
        self.time_since_transition += dt;

        // Check if we need a new transition
        if self.time_since_transition >= TRANSITION_INTERVAL && self.transition_progress >= 1.0 {
            self.current_params = self.target_params.clone();
            self.target_params = CurveParams::new(rng);
            self.transition_progress = 0.0;
            self.time_since_transition = 0.0;
        }

        // Update transition
        if self.transition_progress < 1.0 {
            self.transition_progress += dt / TRANSITION_DURATION;
            self.transition_progress = self.transition_progress.min(1.0);
        }

        // Get interpolated parameters
        let params = self
            .current_params
            .lerp(&self.target_params, smooth_step(self.transition_progress));

        // Calculate position
        let damping_factor = (-params.damping * self.time).exp();
        let x =
            params.amp_a * damping_factor * (params.freq_a * self.time + params.phase_delta).sin();
        let y = params.amp_b * damping_factor * (params.freq_b * self.time).sin();

        self.trail.push_back(Point { x, y });

        // Limit trail length
        while self.trail.len() > MAX_TRAIL_POINTS {
            self.trail.pop_front();
        }
    }

    fn reset(&mut self, rng: &mut impl Rng) {
        let params = CurveParams::new(rng);
        self.current_params = params.clone();
        self.target_params = params;
        self.trail.clear();
        self.time = 0.0;
        self.transition_progress = 0.0;
        self.time_since_transition = 0.0;
    }
}

pub struct LissajousScene {
    curves: Vec<Curve>,
    base: SceneBase,
    rng: rand::rngs::ThreadRng,
}

impl LissajousScene {
    pub fn new() -> Self {
        let mut rng = rand::thread_rng();
        let mut curves = Vec::new();

        for i in 0..NUM_CURVES {
            let palette_position = i as f64 / NUM_CURVES as f64;
            curves.push(Curve::new(&mut rng, palette_position));
        }

        Self {
            curves,
            base: SceneBase::new(),
            rng,
        }
    }
}

impl Default for LissajousScene {
    fn default() -> Self {
        Self::new()
    }
}

impl Scene for LissajousScene {
    fn init(&mut self, width: usize, height: usize, mode: RenderMode) {
        self.base.init(width, height, mode);

        // Reset all curves
        for curve in &mut self.curves {
            curve.reset(&mut self.rng);
        }
    }

    fn update(&mut self, dt: f64, _palette: &Palette, _brightness: f64) {
        for curve in &mut self.curves {
            curve.update(dt, &mut self.rng);
        }
    }

    fn render(&self, buffer: &mut FrameBuffer, palette: &Palette, brightness: f64) {
        let bg = palette.bg_color(brightness);

        match self.base.mode {
            RenderMode::Braille => self.render_braille(buffer, palette, brightness, bg),
            RenderMode::Block | RenderMode::Ascii => {
                self.render_block(buffer, palette, brightness, bg)
            }
        }
    }

    fn resize(&mut self, width: usize, height: usize) {
        self.base.width = width;
        self.base.height = height;
    }

    fn name(&self) -> &str {
        "lissajous"
    }

    fn description(&self) -> &str {
        "Lissajous curves / harmonograph"
    }
}

impl LissajousScene {
    fn render_braille(
        &self,
        buffer: &mut FrameBuffer,
        palette: &Palette,
        brightness: f64,
        bg: Color,
    ) {
        let mut canvas = BrailleCanvas::new(self.base.width, self.base.height);
        canvas.set_bg(bg);

        let pixel_width = canvas.pixel_width as f64;
        let pixel_height = canvas.pixel_height as f64;

        // Scale to fit ~80% of smaller dimension
        let scale = (pixel_width.min(pixel_height) * 0.4)
            .min(pixel_width * 0.4)
            .min(pixel_height * 0.4);
        let center_x = pixel_width / 2.0;
        let center_y = pixel_height / 2.0;

        for curve in &self.curves {
            if curve.trail.len() < 2 {
                continue;
            }

            let trail_len = curve.trail.len();

            for i in 0..trail_len - 1 {
                let p1 = &curve.trail[i];
                let p2 = &curve.trail[i + 1];

                // Convert to screen coordinates
                let x1 = center_x + p1.x * scale;
                let y1 = center_y + p1.y * scale;
                let x2 = center_x + p2.x * scale;
                let y2 = center_y + p2.y * scale;

                // Calculate alpha based on age (older points fade)
                let age_factor = i as f64 / trail_len as f64;
                let alpha = age_factor * age_factor; // Quadratic fade-in

                // Get color from palette
                let color = palette.sample(curve.palette_position, brightness);
                let faded_color = fade_color(color, alpha);

                canvas.draw_line(x1, y1, x2, y2, faded_color);
            }
        }

        canvas.blit(buffer);
    }

    fn render_block(
        &self,
        buffer: &mut FrameBuffer,
        palette: &Palette,
        brightness: f64,
        bg: Color,
    ) {
        buffer.clear_back_with_bg(bg);

        let width = self.base.width as f64;
        let height = self.base.height as f64;

        // Scale to fit ~80% of smaller dimension
        let scale = (width.min(height) * 0.4).min(width * 0.4).min(height * 0.4);
        let center_x = width / 2.0;
        let center_y = height / 2.0;

        // Shade characters for different intensities
        let shades = ['·', '•', '●', '█'];

        for curve in &self.curves {
            let trail_len = curve.trail.len();
            if trail_len == 0 {
                continue;
            }

            for (i, point) in curve.trail.iter().enumerate() {
                // Convert to screen coordinates
                let x = (center_x + point.x * scale) as isize;
                let y = (center_y + point.y * scale) as isize;

                if x >= 0 && x < self.base.width as isize && y >= 0 && y < self.base.height as isize
                {
                    // Calculate alpha based on age
                    let age_factor = i as f64 / trail_len as f64;
                    let alpha = age_factor * age_factor;

                    // Choose shade character based on alpha
                    let shade_idx = (alpha * (shades.len() - 1) as f64).round() as usize;
                    let ch = shades[shade_idx.min(shades.len() - 1)];

                    // Get color from palette
                    let color = palette.sample(curve.palette_position, brightness);
                    let faded_color = fade_color(color, alpha);

                    buffer.set(
                        x as usize,
                        y as usize,
                        Cell {
                            ch,
                            fg: faded_color,
                            bg,
                        },
                    );
                }
            }
        }
    }
}

fn smooth_step(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn fade_color(color: Color, alpha: f64) -> Color {
    match color {
        Color::Rgb { r, g, b } => Color::Rgb {
            r: (r as f64 * alpha) as u8,
            g: (g as f64 * alpha) as u8,
            b: (b as f64 * alpha) as u8,
        },
        other => other,
    }
}

inventory::submit! {
    crate::scene::SceneEntry { factory: || Box::new(LissajousScene::new()) }
}
