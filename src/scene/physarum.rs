use crate::color::palettes::Palette;
use crate::renderer::braille::BrailleCanvas;
use crate::renderer::buffer::{Cell, FrameBuffer};
use crate::scene::base::SceneBase;
use crate::scene::{RenderMode, Scene};
use rand::Rng;
use std::f64::consts::PI;

struct Agent {
    x: f64,
    y: f64,
    angle: f64,
}

impl Agent {
    fn new(x: f64, y: f64, angle: f64) -> Self {
        Self { x, y, angle }
    }
}

pub struct PhysarumScene {
    agents: Vec<Agent>,
    trail_map: Vec<f64>,
    temp_trail_map: Vec<f64>,
    grid_w: usize,
    grid_h: usize,
    base: SceneBase,

    // Simulation parameters
    sensor_distance: f64,
    sensor_angle: f64,
    step_size: f64,
    decay_factor: f64,
    deposit_amount: f64,
}

impl PhysarumScene {
    pub fn new() -> Self {
        Self {
            agents: Vec::new(),
            trail_map: Vec::new(),
            temp_trail_map: Vec::new(),
            grid_w: 0,
            grid_h: 0,
            base: SceneBase::new(),
            sensor_distance: 9.0,
            sensor_angle: PI / 4.0,
            step_size: 1.0,
            decay_factor: 0.95,
            deposit_amount: 5.0,
        }
    }

    fn initialize_agents(&mut self) {
        let mut rng = rand::thread_rng();

        // Scale agent count with terminal size
        let agent_count = ((self.grid_w * self.grid_h) as f64 * 1.5) as usize;
        let agent_count = agent_count.clamp(2000, 4000);

        self.agents.clear();

        // Initialize agents in a circular cluster in the center
        let center_x = self.grid_w as f64 / 2.0;
        let center_y = self.grid_h as f64 / 2.0;
        let radius = (self.grid_w.min(self.grid_h) as f64 / 8.0).max(10.0);

        for _ in 0..agent_count {
            let angle = rng.gen::<f64>() * 2.0 * PI;
            let r = rng.gen::<f64>() * radius;
            let x = center_x + r * angle.cos();
            let y = center_y + r * angle.sin();
            let heading = rng.gen::<f64>() * 2.0 * PI;

            self.agents.push(Agent::new(x, y, heading));
        }
    }

    fn diffuse_and_decay(&mut self) {
        // Diffuse with 3x3 box blur and apply decay
        for y in 0..self.grid_h {
            for x in 0..self.grid_w {
                let mut sum = 0.0;
                let mut count = 0;

                for dy in -1..=1 {
                    for dx in -1..=1 {
                        let nx =
                            ((x as i32 + dx + self.grid_w as i32) % self.grid_w as i32) as usize;
                        let ny =
                            ((y as i32 + dy + self.grid_h as i32) % self.grid_h as i32) as usize;
                        sum += self.trail_map[ny * self.grid_w + nx];
                        count += 1;
                    }
                }

                let avg = sum / count as f64;
                self.temp_trail_map[y * self.grid_w + x] = avg * self.decay_factor;
            }
        }

        // Swap buffers
        std::mem::swap(&mut self.trail_map, &mut self.temp_trail_map);
    }

    fn sense_at(&self, ax: f64, ay: f64, angle: f64, angle_offset: f64) -> f64 {
        let sense_angle = angle + angle_offset;
        let sense_x = ax + sense_angle.cos() * self.sensor_distance;
        let sense_y = ay + sense_angle.sin() * self.sensor_distance;
        let sense_x = ((sense_x % self.grid_w as f64) + self.grid_w as f64) % self.grid_w as f64;
        let sense_y = ((sense_y % self.grid_h as f64) + self.grid_h as f64) % self.grid_h as f64;
        let ix = sense_x as usize;
        let iy = sense_y as usize;
        if ix < self.grid_w && iy < self.grid_h {
            self.trail_map[iy * self.grid_w + ix]
        } else {
            0.0
        }
    }

    fn update_agents(&mut self) {
        let mut rng = rand::thread_rng();

        // Collect sensing data first to avoid borrow conflict
        let sensor_angle = self.sensor_angle;
        let step_size = self.step_size;
        let width = self.grid_w;
        let height = self.grid_h;
        let deposit = self.deposit_amount;

        let senses: Vec<(f64, f64, f64)> = self
            .agents
            .iter()
            .map(|a| {
                let sl = self.sense_at(a.x, a.y, a.angle, -sensor_angle);
                let sf = self.sense_at(a.x, a.y, a.angle, 0.0);
                let sr = self.sense_at(a.x, a.y, a.angle, sensor_angle);
                (sl, sf, sr)
            })
            .collect();

        for (agent, (sense_left, sense_forward, sense_right)) in
            self.agents.iter_mut().zip(senses.iter())
        {
            let sense_left = *sense_left;
            let sense_forward = *sense_forward;
            let sense_right = *sense_right;

            // Rotate toward highest concentration
            if sense_forward > sense_left && sense_forward > sense_right {
                // Continue forward
            } else if sense_forward < sense_left && sense_forward < sense_right {
                if rng.gen::<bool>() {
                    agent.angle -= sensor_angle;
                } else {
                    agent.angle += sensor_angle;
                }
            } else if sense_left > sense_right {
                agent.angle -= sensor_angle;
            } else if sense_right > sense_left {
                agent.angle += sensor_angle;
            }

            agent.angle += (rng.gen::<f64>() - 0.5) * 0.1;

            agent.x += agent.angle.cos() * step_size;
            agent.y += agent.angle.sin() * step_size;

            agent.x = ((agent.x % width as f64) + width as f64) % width as f64;
            agent.y = ((agent.y % height as f64) + height as f64) % height as f64;

            let ix = agent.x as usize;
            let iy = agent.y as usize;
            if ix < width && iy < height {
                let idx = iy * width + ix;
                self.trail_map[idx] = (self.trail_map[idx] + deposit).min(100.0);
            }
        }
    }

    fn render_braille(&self, buffer: &mut FrameBuffer, palette: &Palette, brightness: f64) {
        let mut canvas = BrailleCanvas::new(buffer.width, buffer.height);
        canvas.set_bg(palette.bg_color(brightness));

        // Find max value for normalization
        let max_value = self
            .trail_map
            .iter()
            .copied()
            .fold(0.0f64, f64::max)
            .max(1.0);

        for py in 0..canvas.pixel_height {
            for px in 0..canvas.pixel_width {
                if px < self.grid_w && py < self.grid_h {
                    let value = self.trail_map[py * self.grid_w + px];

                    // Threshold for visibility and map to palette
                    if value > 0.5 {
                        let t = (value / max_value).clamp(0.0, 1.0);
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

        // Find max value for normalization
        let max_value = self
            .trail_map
            .iter()
            .copied()
            .fold(0.0f64, f64::max)
            .max(1.0);

        // Shade characters from light to dark
        let shades = ['█', '▓', '▒', '░', ' '];

        for y in 0..buffer.height.min(self.grid_h) {
            for x in 0..buffer.width.min(self.grid_w) {
                let value = self.trail_map[y * self.grid_w + x];
                let t = (value / max_value).clamp(0.0, 1.0);

                let ch = if t > 0.01 {
                    let shade_idx = ((1.0 - t) * (shades.len() - 1) as f64) as usize;
                    shades[shade_idx.min(shades.len() - 1)]
                } else {
                    ' '
                };

                let fg = palette.sample(t, brightness);

                buffer.set(x, y, Cell { ch, fg, bg });
            }
        }
    }

    fn render_ascii(&self, buffer: &mut FrameBuffer, palette: &Palette, brightness: f64) {
        let bg = palette.bg_color(brightness);
        buffer.clear_back_with_bg(bg);

        // Find max value for normalization
        let max_value = self
            .trail_map
            .iter()
            .copied()
            .fold(0.0f64, f64::max)
            .max(1.0);

        // ASCII characters from dense to sparse
        let chars = ['@', '#', '%', '&', '*', '+', '=', '-', ':', '.', ' '];

        for y in 0..buffer.height.min(self.grid_h) {
            for x in 0..buffer.width.min(self.grid_w) {
                let value = self.trail_map[y * self.grid_w + x];
                let t = (value / max_value).clamp(0.0, 1.0);

                let ch = if t > 0.01 {
                    let char_idx = ((1.0 - t) * (chars.len() - 1) as f64) as usize;
                    chars[char_idx.min(chars.len() - 1)]
                } else {
                    ' '
                };

                let fg = palette.sample(t, brightness);

                buffer.set(x, y, Cell { ch, fg, bg });
            }
        }
    }
}

impl Scene for PhysarumScene {
    fn init(&mut self, width: usize, height: usize, mode: RenderMode) {
        self.base.init(width, height, mode);

        match mode {
            RenderMode::Braille => {
                // Braille mode uses pixel resolution
                self.grid_w = width * 2;
                self.grid_h = height * 4;
            }
            RenderMode::Block | RenderMode::Ascii => {
                // Block/Ascii mode uses terminal resolution
                self.grid_w = width;
                self.grid_h = height;
            }
        }

        // Initialize trail maps
        let size = self.grid_w * self.grid_h;
        self.trail_map = vec![0.0; size];
        self.temp_trail_map = vec![0.0; size];

        // Initialize agents
        self.initialize_agents();
    }

    fn update(&mut self, _dt: f64, _palette: &Palette, _brightness: f64) {
        // Update agents (motor stage)
        self.update_agents();

        // Diffuse and decay trail map
        self.diffuse_and_decay();
    }

    fn render(&self, buffer: &mut FrameBuffer, palette: &Palette, brightness: f64) {
        match self.base.mode {
            RenderMode::Braille => self.render_braille(buffer, palette, brightness),
            RenderMode::Block => self.render_block(buffer, palette, brightness),
            RenderMode::Ascii => self.render_ascii(buffer, palette, brightness),
        }
    }

    fn resize(&mut self, width: usize, height: usize) {
        // Reinitialize with new size
        self.init(width, height, self.base.mode);
    }

    fn name(&self) -> &str {
        "physarum"
    }

    fn description(&self) -> &str {
        "Slime mold transport network simulation"
    }
}

inventory::submit! {
    crate::scene::SceneEntry { factory: || Box::new(PhysarumScene::new()) }
}
