use crate::color::palettes::Palette;
use crate::renderer::braille::BrailleCanvas;
use crate::renderer::buffer::{Cell, FrameBuffer};
use crate::scene::base::SceneBase;
use crate::scene::{RenderMode, Scene};
use rand::Rng;

pub struct SmoothLife {
    grid_w: usize,
    grid_h: usize,
    grid: Vec<f64>,
    temp_grid: Vec<f64>,
    base: SceneBase,
    kernel_offsets: Vec<(isize, isize, f64)>,
    inner_kernel_offsets: Vec<(isize, isize, f64)>,
}

impl SmoothLife {
    pub fn new() -> Self {
        Self {
            grid_w: 0,
            grid_h: 0,
            grid: Vec::new(),
            temp_grid: Vec::new(),
            base: SceneBase::new(),
            kernel_offsets: Vec::new(),
            inner_kernel_offsets: Vec::new(),
        }
    }

    fn initialize_grid(&mut self) {
        let mut rng = rand::thread_rng();
        self.grid.clear();
        self.grid.resize(self.grid_w * self.grid_h, 0.0);

        // Initialize with 30% random fill
        for cell in self.grid.iter_mut() {
            if rng.gen::<f64>() < 0.3 {
                *cell = rng.gen_range(0.5..1.0);
            }
        }

        self.temp_grid = self.grid.clone();
    }

    fn build_kernel(&mut self) {
        self.kernel_offsets.clear();
        self.inner_kernel_offsets.clear();

        let outer_radius = 5.0;
        let inner_radius = 2.0;

        let outer_r2 = outer_radius * outer_radius;
        let inner_r2 = inner_radius * inner_radius;

        let mut outer_sum = 0.0;
        let mut inner_sum = 0.0;

        // Build outer annulus kernel (outer ring)
        for dy in -(outer_radius as isize)..=(outer_radius as isize) {
            for dx in -(outer_radius as isize)..=(outer_radius as isize) {
                let dist2 = (dx * dx + dy * dy) as f64;
                if dist2 > inner_r2 && dist2 <= outer_r2 {
                    let weight = 1.0;
                    self.kernel_offsets.push((dx, dy, weight));
                    outer_sum += weight;
                }
            }
        }

        // Normalize outer kernel
        for (_, _, w) in self.kernel_offsets.iter_mut() {
            *w /= outer_sum;
        }

        // Build inner kernel
        for dy in -(inner_radius as isize)..=(inner_radius as isize) {
            for dx in -(inner_radius as isize)..=(inner_radius as isize) {
                let dist2 = (dx * dx + dy * dy) as f64;
                if dist2 <= inner_r2 {
                    let weight = 1.0;
                    self.inner_kernel_offsets.push((dx, dy, weight));
                    inner_sum += weight;
                }
            }
        }

        // Normalize inner kernel
        for (_, _, w) in self.inner_kernel_offsets.iter_mut() {
            *w /= inner_sum;
        }
    }

    fn get(&self, x: isize, y: isize) -> f64 {
        if x < 0 || y < 0 || x >= self.grid_w as isize || y >= self.grid_h as isize {
            return 0.0;
        }
        self.grid[y as usize * self.grid_w + x as usize]
    }

    fn convolve(&self, x: usize, y: usize) -> (f64, f64) {
        let mut outer_sum = 0.0;
        let mut inner_sum = 0.0;

        let x = x as isize;
        let y = y as isize;

        // Compute outer ring average
        for &(dx, dy, weight) in &self.kernel_offsets {
            outer_sum += self.get(x + dx, y + dy) * weight;
        }

        // Compute inner circle average
        for &(dx, dy, weight) in &self.inner_kernel_offsets {
            inner_sum += self.get(x + dx, y + dy) * weight;
        }

        (inner_sum, outer_sum)
    }

    fn sigmoid(x: f64, center: f64, steepness: f64) -> f64 {
        1.0 / (1.0 + (-(x - center) * steepness).exp())
    }

    fn transition_function(inner: f64, outer: f64, current: f64) -> f64 {
        // Birth/survival based on outer ring density
        // Survive/birth in narrow band around 0.12-0.15
        let target_density = 0.135;
        let band_width = 0.03;

        let activation = Self::sigmoid(outer, target_density, 100.0);
        let deactivation = Self::sigmoid(outer, target_density + band_width, 100.0);

        // Growth function: peaks in the target band
        let growth = activation - deactivation;

        // Decay factor based on inner density (self-crowding)
        let decay = 1.0 - inner * 0.5;

        // Compute target state
        let target = if growth > 0.5 {
            growth * decay
        } else {
            current * 0.95 // slow decay
        };

        // Return change rate
        (target - current) * 0.3
    }

    fn simulate_step(&mut self, dt: f64) {
        let sim_speed = 2.0;
        let dt_sim = dt * sim_speed;

        for y in 0..self.grid_h {
            for x in 0..self.grid_w {
                let idx = y * self.grid_w + x;
                let current = self.grid[idx];

                let (inner, outer) = self.convolve(x, y);
                let delta = Self::transition_function(inner, outer, current);

                let new_val = (current + delta * dt_sim).clamp(0.0, 1.0);
                self.temp_grid[idx] = new_val;
            }
        }

        std::mem::swap(&mut self.grid, &mut self.temp_grid);
    }

    fn render_braille(&self, buffer: &mut FrameBuffer, palette: &Palette, brightness: f64) {
        let mut canvas = BrailleCanvas::new(buffer.width, buffer.height);
        let bg = palette.bg_color(brightness);
        canvas.set_bg(bg);

        let threshold = 0.3;

        for py in 0..canvas.pixel_height {
            for px in 0..canvas.pixel_width {
                let gx = (px * self.grid_w) / canvas.pixel_width;
                let gy = (py * self.grid_h) / canvas.pixel_height;

                if gx >= self.grid_w || gy >= self.grid_h {
                    continue;
                }

                let idx = gy * self.grid_w + gx;
                let val = self.grid[idx];

                if val > threshold {
                    let color = palette.sample(val, brightness);
                    canvas.set_pixel_colored(px, py, color);
                }
            }
        }

        canvas.blit(buffer);
    }

    fn render_block(&self, buffer: &mut FrameBuffer, palette: &Palette, brightness: f64) {
        let bg = palette.bg_color(brightness);
        buffer.clear_back_with_bg(bg);

        let shades = [' ', '░', '▒', '▓', '█'];

        for y in 0..buffer.height {
            for x in 0..buffer.width {
                let gx = (x * self.grid_w) / buffer.width;
                let gy = (y * self.grid_h) / buffer.height;

                if gx >= self.grid_w || gy >= self.grid_h {
                    continue;
                }

                let idx = gy * self.grid_w + gx;
                let val = self.grid[idx];

                let shade_idx = (val * (shades.len() - 1) as f64) as usize;
                let ch = shades[shade_idx.min(shades.len() - 1)];

                let fg = if val > 0.1 {
                    palette.sample(val, brightness)
                } else {
                    bg
                };

                buffer.set(x, y, Cell { ch, fg, bg });
            }
        }
    }

    fn render_ascii(&self, buffer: &mut FrameBuffer, palette: &Palette, brightness: f64) {
        let bg = palette.bg_color(brightness);
        buffer.clear_back_with_bg(bg);

        let chars = [' ', '.', ':', '-', '=', '+', '*', '#', '%', '@'];

        for y in 0..buffer.height {
            for x in 0..buffer.width {
                let gx = (x * self.grid_w) / buffer.width;
                let gy = (y * self.grid_h) / buffer.height;

                if gx >= self.grid_w || gy >= self.grid_h {
                    continue;
                }

                let idx = gy * self.grid_w + gx;
                let val = self.grid[idx];

                let char_idx = (val * (chars.len() - 1) as f64) as usize;
                let ch = chars[char_idx.min(chars.len() - 1)];

                let fg = if val > 0.1 {
                    palette.sample(val, brightness)
                } else {
                    bg
                };

                buffer.set(x, y, Cell { ch, fg, bg });
            }
        }
    }

    fn calculate_simulation_dimensions(
        mode: RenderMode,
        term_width: usize,
        term_height: usize,
    ) -> (usize, usize) {
        match mode {
            RenderMode::Braille => {
                // Braille has 2x4 pixels per character
                let pixel_width = term_width * 2;
                let pixel_height = term_height * 4;
                // Run simulation at half resolution for performance
                (pixel_width / 2, pixel_height / 2)
            }
            RenderMode::Block | RenderMode::Ascii => {
                // Use terminal dimensions directly
                (term_width, term_height)
            }
        }
    }
}

impl Scene for SmoothLife {
    fn init(&mut self, width: usize, height: usize, mode: RenderMode) {
        self.base.init(width, height, mode);
        let (sim_width, sim_height) = Self::calculate_simulation_dimensions(mode, width, height);
        self.grid_w = sim_width.max(10);
        self.grid_h = sim_height.max(10);

        self.build_kernel();
        self.initialize_grid();
    }

    fn update(&mut self, dt: f64, _palette: &Palette, _brightness: f64) {
        self.base.time += dt;
        self.simulate_step(dt);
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
        let (sim_width, sim_height) =
            Self::calculate_simulation_dimensions(self.base.mode, width, height);
        if sim_width != self.grid_w || sim_height != self.grid_h {
            self.grid_w = sim_width.max(10);
            self.grid_h = sim_height.max(10);
            self.build_kernel();
            self.initialize_grid();
        }
    }

    fn name(&self) -> &str {
        "smoothlife"
    }

    fn description(&self) -> &str {
        "Continuous Game of Life (fluid cellular automata)"
    }
}

inventory::submit! {
    crate::scene::SceneEntry { factory: || Box::new(SmoothLife::new()) }
}
