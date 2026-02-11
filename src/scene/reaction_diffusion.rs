use crate::color::palettes::Palette;
use crate::renderer::braille::BrailleCanvas;
use crate::renderer::buffer::{Cell, FrameBuffer};
use crate::scene::base::SceneBase;
use crate::scene::{RenderMode, Scene};
use rand::Rng;

pub struct ReactionDiffusion {
    grid_w: usize,
    grid_h: usize,
    base: SceneBase,
    grid_a: Vec<f64>,
    grid_b: Vec<f64>,
    temp_a: Vec<f64>,
    temp_b: Vec<f64>,
    da: f64,
    db: f64,
    f: f64,
    k: f64,
    reseed_interval: f64,
}

impl ReactionDiffusion {
    pub fn new() -> Self {
        Self {
            grid_w: 0,
            grid_h: 0,
            base: SceneBase::new(),
            grid_a: Vec::new(),
            grid_b: Vec::new(),
            temp_a: Vec::new(),
            temp_b: Vec::new(),
            da: 1.0,
            db: 0.5,
            f: 0.055,
            k: 0.062,
            reseed_interval: 60.0,
        }
    }

    fn idx(&self, x: usize, y: usize) -> usize {
        y * self.grid_w + x
    }

    fn laplacian(&self, grid: &[f64], x: usize, y: usize) -> f64 {
        let center = grid[self.idx(x, y)];
        let left = grid[self.idx(if x > 0 { x - 1 } else { self.grid_w - 1 }, y)];
        let right = grid[self.idx(if x < self.grid_w - 1 { x + 1 } else { 0 }, y)];
        let up = grid[self.idx(x, if y > 0 { y - 1 } else { self.grid_h - 1 })];
        let down = grid[self.idx(x, if y < self.grid_h - 1 { y + 1 } else { 0 })];

        left + right + up + down - 4.0 * center
    }

    fn step(&mut self) {
        // Compute next state
        for y in 0..self.grid_h {
            for x in 0..self.grid_w {
                let idx = self.idx(x, y);
                let a = self.grid_a[idx];
                let b = self.grid_b[idx];

                let lap_a = self.laplacian(&self.grid_a, x, y);
                let lap_b = self.laplacian(&self.grid_b, x, y);

                let reaction = a * b * b;

                self.temp_a[idx] = a + (self.da * lap_a - reaction + self.f * (1.0 - a));
                self.temp_b[idx] = b + (self.db * lap_b + reaction - (self.k + self.f) * b);

                // Clamp values
                self.temp_a[idx] = self.temp_a[idx].clamp(0.0, 1.0);
                self.temp_b[idx] = self.temp_b[idx].clamp(0.0, 1.0);
            }
        }

        // Swap buffers
        std::mem::swap(&mut self.grid_a, &mut self.temp_a);
        std::mem::swap(&mut self.grid_b, &mut self.temp_b);
    }

    fn seed_patch(&mut self, cx: usize, cy: usize, radius: usize) {
        for y in 0..self.grid_h {
            for x in 0..self.grid_w {
                let dx = x as i32 - cx as i32;
                let dy = y as i32 - cy as i32;
                let dist_sq = (dx * dx + dy * dy) as f64;
                let r_sq = (radius * radius) as f64;

                if dist_sq <= r_sq {
                    let idx = self.idx(x, y);
                    self.grid_b[idx] = 1.0;
                }
            }
        }
    }

    fn initialize_grid(&mut self) {
        let size = self.grid_w * self.grid_h;
        self.grid_a = vec![1.0; size];
        self.grid_b = vec![0.0; size];
        self.temp_a = vec![0.0; size];
        self.temp_b = vec![0.0; size];

        // Seed initial random patches
        let mut rng = rand::thread_rng();
        let num_seeds = rng.gen_range(3..8);
        for _ in 0..num_seeds {
            let cx = rng.gen_range(0..self.grid_w);
            let cy = rng.gen_range(0..self.grid_h);
            let radius = rng.gen_range(2..6);
            self.seed_patch(cx, cy, radius);
        }
    }

    fn render_braille(&self, buffer: &mut FrameBuffer, palette: &Palette, brightness: f64) {
        let mut canvas = BrailleCanvas::new(buffer.width, buffer.height);
        let bg = palette.bg_color(brightness);
        canvas.set_bg(bg);

        // Map simulation grid to braille pixels
        for py in 0..canvas.pixel_height {
            for px in 0..canvas.pixel_width {
                // Map pixel coordinates to simulation grid
                let sim_x = (px * self.grid_w) / canvas.pixel_width;
                let sim_y = (py * self.grid_h) / canvas.pixel_height;

                if sim_x < self.grid_w && sim_y < self.grid_h {
                    let b_val = self.grid_b[self.idx(sim_x, sim_y)];

                    if b_val > 0.1 {
                        // Map B concentration to color
                        let t = b_val.clamp(0.0, 1.0);
                        let fg = palette.sample(t, brightness);
                        canvas.set_pixel_colored(px, py, fg);
                    }
                }
            }
        }

        canvas.blit(buffer);
    }

    fn render_block(&self, buffer: &mut FrameBuffer, palette: &Palette, brightness: f64) {
        let bg = palette.bg_color(brightness);
        buffer.clear_back_with_bg(bg);

        let shade_chars = [' ', '░', '▒', '▓', '█'];

        for y in 0..buffer.height.min(self.grid_h) {
            for x in 0..buffer.width.min(self.grid_w) {
                let b_val = self.grid_b[self.idx(x, y)];

                if b_val > 0.05 {
                    let t = b_val.clamp(0.0, 1.0);
                    let fg = palette.sample(t, brightness);

                    // Choose character based on concentration
                    let char_idx = (t * (shade_chars.len() - 1) as f64) as usize;
                    let ch = shade_chars[char_idx.min(shade_chars.len() - 1)];

                    buffer.set(x, y, Cell { ch, fg, bg });
                }
            }
        }
    }

    fn render_ascii(&self, buffer: &mut FrameBuffer, palette: &Palette, brightness: f64) {
        let bg = palette.bg_color(brightness);
        buffer.clear_back_with_bg(bg);

        let ascii_chars = [' ', '.', ':', '-', '=', '+', '*', '#', '%', '@'];

        for y in 0..buffer.height.min(self.grid_h) {
            for x in 0..buffer.width.min(self.grid_w) {
                let b_val = self.grid_b[self.idx(x, y)];

                if b_val > 0.05 {
                    let t = b_val.clamp(0.0, 1.0);
                    let fg = palette.sample(t, brightness);

                    // Choose character based on concentration
                    let char_idx = (t * (ascii_chars.len() - 1) as f64) as usize;
                    let ch = ascii_chars[char_idx.min(ascii_chars.len() - 1)];

                    buffer.set(x, y, Cell { ch, fg, bg });
                }
            }
        }
    }
}

impl Scene for ReactionDiffusion {
    fn init(&mut self, width: usize, height: usize, mode: RenderMode) {
        self.base.init(width, height, mode);

        // Choose simulation resolution based on mode
        match mode {
            RenderMode::Braille => {
                self.grid_w = (width * 2) / 2;
                self.grid_h = (height * 4) / 2;
            }
            RenderMode::Block | RenderMode::Ascii => {
                self.grid_w = width;
                self.grid_h = height;
            }
        }

        self.initialize_grid();
    }

    fn update(&mut self, dt: f64, _palette: &Palette, _brightness: f64) {
        self.base.time += dt;

        // Run multiple simulation steps per frame for visible evolution
        let steps_per_frame = 6;
        for _ in 0..steps_per_frame {
            self.step();
        }

        // Periodically reseed to keep patterns dynamic
        if self.base.time >= self.reseed_interval {
            self.base.time = 0.0;
            let mut rng = rand::thread_rng();
            let cx = rng.gen_range(0..self.grid_w);
            let cy = rng.gen_range(0..self.grid_h);
            let radius = rng.gen_range(3..7);
            self.seed_patch(cx, cy, radius);
        }
    }

    fn render(&self, buffer: &mut FrameBuffer, palette: &Palette, brightness: f64) {
        match self.base.mode {
            RenderMode::Braille => self.render_braille(buffer, palette, brightness),
            RenderMode::Block => self.render_block(buffer, palette, brightness),
            RenderMode::Ascii => self.render_ascii(buffer, palette, brightness),
        }
    }

    fn resize(&mut self, width: usize, height: usize) {
        let old_width = self.grid_w;
        let old_height = self.grid_h;

        self.base.init(width, height, self.base.mode);

        // Update simulation resolution
        match self.base.mode {
            RenderMode::Braille => {
                self.grid_w = (width * 2) / 2;
                self.grid_h = (height * 4) / 2;
            }
            RenderMode::Block | RenderMode::Ascii => {
                self.grid_w = width;
                self.grid_h = height;
            }
        }

        // Only reinitialize if dimensions actually changed
        if self.grid_w != old_width || self.grid_h != old_height {
            self.initialize_grid();
        }
    }

    fn name(&self) -> &str {
        "reaction"
    }

    fn description(&self) -> &str {
        "Gray-Scott reaction-diffusion (organic patterns)"
    }
}

inventory::submit! {
    crate::scene::SceneEntry { factory: || Box::new(ReactionDiffusion::new()) }
}
