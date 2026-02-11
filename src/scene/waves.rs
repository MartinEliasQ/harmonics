use crate::color::palettes::Palette;
use crate::renderer::braille::BrailleCanvas;
use crate::renderer::buffer::{Cell, FrameBuffer};
use crate::scene::base::SceneBase;
use crate::scene::{RenderMode, Scene};

struct WaveSource {
    x: f64,
    y: f64,
    cx: f64,
    cy: f64,
    radius: f64,
    orbit_speed: f64,
    orbit_phase: f64,
    frequency: f64,
    amplitude: f64,
}

pub struct WaveScene {
    grid: Vec<f64>,
    prev_grid: Vec<f64>,
    grid_w: usize,
    grid_h: usize,
    sources: Vec<WaveSource>,
    base: SceneBase,
    damping: f64,
}

impl WaveScene {
    pub fn new() -> Self {
        Self {
            grid: Vec::new(),
            prev_grid: Vec::new(),
            grid_w: 0,
            grid_h: 0,
            sources: Vec::new(),
            base: SceneBase::new(),
            damping: 0.997,
        }
    }

    fn create_sources(grid_w: usize, grid_h: usize) -> Vec<WaveSource> {
        let cx = grid_w as f64 / 2.0;
        let cy = grid_h as f64 / 2.0;
        let spread = (grid_w.min(grid_h) as f64) * 0.25;

        vec![
            WaveSource {
                x: cx,
                y: cy,
                cx: cx - spread * 0.5,
                cy: cy - spread * 0.3,
                radius: spread * 0.4,
                orbit_speed: 0.15,
                orbit_phase: 0.0,
                frequency: 0.8,
                amplitude: 2.0,
            },
            WaveSource {
                x: cx,
                y: cy,
                cx: cx + spread * 0.4,
                cy: cy + spread * 0.2,
                radius: spread * 0.3,
                orbit_speed: 0.12,
                orbit_phase: std::f64::consts::PI * 0.7,
                frequency: 1.1,
                amplitude: 1.8,
            },
            WaveSource {
                x: cx,
                y: cy,
                cx,
                cy: cy + spread * 0.5,
                radius: spread * 0.35,
                orbit_speed: 0.1,
                orbit_phase: std::f64::consts::PI * 1.3,
                frequency: 0.6,
                amplitude: 1.5,
            },
        ]
    }
}

impl Scene for WaveScene {
    fn init(&mut self, width: usize, height: usize, mode: RenderMode) {
        self.base.init(width, height, mode);

        // The simulation runs at pixel resolution (braille = 2x width, 4x height).
        self.grid_w = self.base.pixel_width;
        self.grid_h = self.base.pixel_height;

        let size = self.grid_w * self.grid_h;
        self.grid = vec![0.0; size];
        self.prev_grid = vec![0.0; size];

        self.sources = Self::create_sources(self.grid_w, self.grid_h);
    }

    fn update(&mut self, dt: f64, _palette: &Palette, _brightness: f64) {
        self.base.time += dt;

        let w = self.grid_w;
        let h = self.grid_h;
        if w < 3 || h < 3 {
            return;
        }

        // Update source positions along circular orbits
        for source in &mut self.sources {
            let angle = self.base.time * source.orbit_speed + source.orbit_phase;
            source.x = source.cx + angle.cos() * source.radius;
            source.y = source.cy + angle.sin() * source.radius;
        }

        // Inject oscillating waves at each source location and its immediate
        // neighbors so the injection point is not a single harsh pixel.
        for source in &self.sources {
            let sx = source.x as isize;
            let sy = source.y as isize;
            if sx >= 0 && sx < w as isize && sy >= 0 && sy < h as isize {
                let val = (self.base.time * source.frequency * std::f64::consts::TAU).sin()
                    * source.amplitude;
                self.grid[sy as usize * w + sx as usize] = val;
                for dy in -1_isize..=1 {
                    for dx in -1_isize..=1 {
                        let nx = sx + dx;
                        let ny = sy + dy;
                        if nx >= 0 && nx < w as isize && ny >= 0 && ny < h as isize {
                            self.grid[ny as usize * w + nx as usize] = val * 0.7;
                        }
                    }
                }
            }
        }

        // Propagate the wave equation via finite differences:
        //   new[i] = 2*cur[i] - prev[i] + c^2 * laplacian(cur, i)
        // then apply damping to slowly bleed energy.
        let c2: f64 = 0.2;
        let mut new_grid = vec![0.0; w * h];

        for y in 1..h - 1 {
            for x in 1..w - 1 {
                let idx = y * w + x;
                let laplacian = self.grid[idx - 1]
                    + self.grid[idx + 1]
                    + self.grid[idx - w]
                    + self.grid[idx + w]
                    - 4.0 * self.grid[idx];
                new_grid[idx] =
                    (2.0 * self.grid[idx] - self.prev_grid[idx] + c2 * laplacian) * self.damping;
            }
        }

        self.prev_grid = std::mem::replace(&mut self.grid, new_grid);
    }

    fn render(&self, buffer: &mut FrameBuffer, palette: &Palette, brightness: f64) {
        let bg = palette.bg_color(brightness);

        match self.base.mode {
            RenderMode::Braille => {
                let mut canvas = BrailleCanvas::new(self.base.width, self.base.height);
                canvas.set_bg(bg);

                let pw = canvas.pixel_width;
                let ph = canvas.pixel_height;

                for py in 0..ph.min(self.grid_h) {
                    for px in 0..pw.min(self.grid_w) {
                        let val = self.grid[py * self.grid_w + px];
                        let intensity = val.abs();
                        if intensity > 0.15 {
                            let t = (val * 0.25 + 0.5).clamp(0.0, 1.0);
                            let bright = brightness * intensity.clamp(0.3, 1.0);
                            let fg = palette.sample(t, bright);
                            canvas.set_pixel_colored(px, py, fg);
                        }
                    }
                }

                canvas.blit(buffer);
            }
            _ => {
                // Block / ASCII fallback: render at terminal resolution
                buffer.clear_back_with_bg(bg);
                for y in 0..self.base.height.min(self.grid_h) {
                    for x in 0..self.base.width.min(self.grid_w) {
                        let val = self.grid[y * self.grid_w + x];
                        let intensity = val.abs().min(1.0);
                        if intensity > 0.05 {
                            let t = (val * 0.25 + 0.5).clamp(0.0, 1.0);
                            let fg = palette.sample(t, brightness);
                            let ch = match (intensity * 4.0) as u32 {
                                0 => ' ',
                                1 => '\u{2591}', // light shade
                                2 => '\u{2592}', // medium shade
                                3 => '\u{2593}', // dark shade
                                _ => '\u{2588}', // full block
                            };
                            buffer.set(x, y, Cell { ch, fg, bg });
                        }
                    }
                }
            }
        }
    }

    fn resize(&mut self, width: usize, height: usize) {
        self.init(width, height, self.base.mode);
    }

    fn name(&self) -> &str {
        "waves"
    }

    fn description(&self) -> &str {
        "Wave interference patterns"
    }
}

inventory::submit! {
    crate::scene::SceneEntry { factory: || Box::new(WaveScene::new()) }
}
