use crate::color::palettes::Palette;
use crate::renderer::braille::BrailleCanvas;
use crate::renderer::buffer::{Cell, FrameBuffer};
use crate::scene::base::SceneBase;
use crate::scene::{RenderMode, Scene};
use rand::Rng;

pub struct Attractor {
    base: SceneBase,

    // Attractor parameters that drift over time
    a: f64,
    b: f64,
    c: f64,
    d: f64,

    // Current attractor state
    x: f64,
    y: f64,

    // Density grid for both modes
    density_grid: Vec<Vec<u32>>,
    grid_width: usize,
    grid_height: usize,

    frame_count: u32,
    max_density: u32,
}

impl Attractor {
    pub fn new() -> Self {
        let mut rng = rand::thread_rng();

        Self {
            base: SceneBase::new(),

            // Classic Clifford parameters
            a: 1.7,
            b: 1.7,
            c: 0.6,
            d: 1.2,

            // Random starting position
            x: rng.gen_range(-1.0..1.0),
            y: rng.gen_range(-1.0..1.0),

            density_grid: Vec::new(),
            grid_width: 0,
            grid_height: 0,

            frame_count: 0,
            max_density: 1,
        }
    }

    fn init_density_grid(&mut self) {
        self.density_grid = vec![vec![0; self.grid_width]; self.grid_height];
        self.max_density = 1;
    }

    fn attractor_step(&self, x: f64, y: f64) -> (f64, f64) {
        let x_new = (self.a * y).sin() + self.c * (self.a * x).cos();
        let y_new = (self.b * x).sin() + self.d * (self.b * y).cos();
        (x_new, y_new)
    }

    fn map_to_screen(&self, x: f64, y: f64) -> (i32, i32) {
        // Map attractor range -3..3 to screen coordinates
        let screen_x = ((x + 3.0) / 6.0 * self.grid_width as f64) as i32;
        let screen_y = ((y + 3.0) / 6.0 * self.grid_height as f64) as i32;
        (screen_x, screen_y)
    }

    fn accumulate_density(&mut self) {
        let mut x = self.x;
        let mut y = self.y;

        // Run iterations to build up density
        for _ in 0..5000 {
            let (x_new, y_new) = self.attractor_step(x, y);
            x = x_new;
            y = y_new;

            let (sx, sy) = self.map_to_screen(x, y);

            // Bounds check
            if sx >= 0 && sx < self.grid_width as i32 && sy >= 0 && sy < self.grid_height as i32 {
                let density = &mut self.density_grid[sy as usize][sx as usize];
                *density = density.saturating_add(1);
                if *density > self.max_density {
                    self.max_density = *density;
                }
            }
        }

        // Update state
        self.x = x;
        self.y = y;
    }

    fn render_braille(&self, buffer: &mut FrameBuffer, palette: &Palette, brightness: f64) {
        let mut canvas = BrailleCanvas::new(self.base.width, self.base.height);
        let bg = palette.bg_color(brightness);
        canvas.set_bg(bg);

        // Render density grid to canvas
        for py in 0..canvas.pixel_height {
            for px in 0..canvas.pixel_width {
                if py < self.grid_height && px < self.grid_width {
                    let density = self.density_grid[py][px];

                    if density > 0 {
                        // Normalize density to 0..1 for color mapping
                        let t = (density as f64 / self.max_density as f64).min(1.0);
                        let color = palette.sample(t, brightness);
                        canvas.set_pixel_colored(px, py, color);
                    }
                }
            }
        }

        canvas.blit(buffer);
    }

    fn render_block(&self, buffer: &mut FrameBuffer, palette: &Palette, brightness: f64) {
        let bg = palette.bg_color(brightness);
        buffer.clear_back_with_bg(bg);

        // Shade characters for density visualization
        let shades = [' ', '░', '▒', '▓', '█'];

        for y in 0..self.base.height {
            for x in 0..self.base.width {
                if y < self.grid_height && x < self.grid_width {
                    let density = self.density_grid[y][x];

                    if density > 0 {
                        // Normalize density to 0..1
                        let t = (density as f64 / self.max_density as f64).min(1.0);

                        // Pick shade character based on density
                        let shade_idx = (t * (shades.len() - 1) as f64) as usize;
                        let ch = shades[shade_idx.min(shades.len() - 1)];

                        // Color based on density
                        let color = palette.sample(t, brightness);

                        buffer.set(x, y, Cell { ch, fg: color, bg });
                    }
                }
            }
        }
    }

    fn render_ascii(&self, buffer: &mut FrameBuffer, palette: &Palette, brightness: f64) {
        let bg = palette.bg_color(brightness);
        buffer.clear_back_with_bg(bg);

        // ASCII characters for different density levels
        let ascii_chars = [' ', '.', ':', '-', '=', '+', '*', '#', '%', '@'];

        for y in 0..self.base.height {
            for x in 0..self.base.width {
                if y < self.grid_height && x < self.grid_width {
                    let density = self.density_grid[y][x];

                    if density > 0 {
                        // Normalize density to 0..1
                        let t = (density as f64 / self.max_density as f64).min(1.0);

                        // Pick ASCII character based on density
                        let char_idx = (t * (ascii_chars.len() - 1) as f64) as usize;
                        let ch = ascii_chars[char_idx.min(ascii_chars.len() - 1)];

                        // Color based on density
                        let color = palette.sample(t, brightness);

                        buffer.set(x, y, Cell { ch, fg: color, bg });
                    }
                }
            }
        }
    }
}

impl Scene for Attractor {
    fn init(&mut self, width: usize, height: usize, mode: RenderMode) {
        self.base.init(width, height, mode);
        self.grid_width = self.base.pixel_width;
        self.grid_height = self.base.pixel_height;

        self.init_density_grid();
    }

    fn update(&mut self, dt: f64, _palette: &Palette, _brightness: f64) {
        self.base.time += dt;
        self.frame_count += 1;

        // Clear density grid periodically for fresh patterns
        if self.frame_count.is_multiple_of(120) {
            self.init_density_grid();
        }

        // Drift parameters over time to morph the attractor
        self.a = 1.7 + (self.base.time * 0.1).sin() * 0.3;
        self.b = 1.7 + (self.base.time * 0.13).sin() * 0.3;
        self.c = 0.6 + (self.base.time * 0.17).cos() * 0.3;
        self.d = 1.2 + (self.base.time * 0.11).cos() * 0.3;

        // Accumulate density from attractor iterations
        self.accumulate_density();
    }

    fn render(&self, buffer: &mut FrameBuffer, palette: &Palette, brightness: f64) {
        match self.base.mode {
            RenderMode::Braille => self.render_braille(buffer, palette, brightness),
            RenderMode::Block => self.render_block(buffer, palette, brightness),
            RenderMode::Ascii => self.render_ascii(buffer, palette, brightness),
        }
    }

    fn resize(&mut self, width: usize, height: usize) {
        self.base.init(width, height, self.base.mode);
        self.grid_width = self.base.pixel_width;
        self.grid_height = self.base.pixel_height;

        self.init_density_grid();
    }

    fn name(&self) -> &str {
        "attractor"
    }

    fn description(&self) -> &str {
        "Clifford strange attractor morphing patterns"
    }
}

inventory::submit! {
    crate::scene::SceneEntry { factory: || Box::new(Attractor::new()) }
}
