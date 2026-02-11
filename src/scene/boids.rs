use crate::color::palettes::Palette;
use crate::renderer::braille::BrailleCanvas;
use crate::renderer::buffer::{Cell, FrameBuffer};
use crate::scene::base::SceneBase;
use crate::scene::{RenderMode, Scene};
use rand::Rng;
use std::f64::consts::TAU;

const SEPARATION_RADIUS: f64 = 15.0;
const ALIGNMENT_RADIUS: f64 = 40.0;
const COHESION_RADIUS: f64 = 40.0;

const SEPARATION_WEIGHT: f64 = 1.5;
const ALIGNMENT_WEIGHT: f64 = 1.0;
const COHESION_WEIGHT: f64 = 1.0;

const MAX_SPEED: f64 = 80.0;
const MAX_FORCE: f64 = 2.0;

#[derive(Clone)]
struct Boid {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
}

impl Boid {
    fn new(x: f64, y: f64) -> Self {
        let mut rng = rand::thread_rng();
        let angle = rng.gen::<f64>() * TAU;
        let speed = rng.gen_range(20.0..60.0);
        Self {
            x,
            y,
            vx: angle.cos() * speed,
            vy: angle.sin() * speed,
        }
    }

    fn heading(&self) -> f64 {
        self.vy.atan2(self.vx)
    }

    fn speed(&self) -> f64 {
        (self.vx * self.vx + self.vy * self.vy).sqrt()
    }
}

pub struct BoidsScene {
    boids: Vec<Boid>,
    sim_w: f64,
    sim_h: f64,
    base: SceneBase,
}

impl BoidsScene {
    pub fn new() -> Self {
        Self {
            boids: Vec::new(),
            sim_w: 0.0,
            sim_h: 0.0,
            base: SceneBase::new(),
        }
    }

    fn distance_squared(&self, x1: f64, y1: f64, x2: f64, y2: f64) -> f64 {
        let dx = self.wrap_distance(x1, x2, self.sim_w);
        let dy = self.wrap_distance(y1, y2, self.sim_h);
        dx * dx + dy * dy
    }

    fn wrap_distance(&self, a: f64, b: f64, max: f64) -> f64 {
        let diff = a - b;
        if diff.abs() > max / 2.0 {
            if diff > 0.0 {
                diff - max
            } else {
                diff + max
            }
        } else {
            diff
        }
    }

    fn separation(&self, boid_idx: usize) -> (f64, f64) {
        let boid = &self.boids[boid_idx];
        let mut steer_x = 0.0;
        let mut steer_y = 0.0;
        let mut count = 0;

        for (i, other) in self.boids.iter().enumerate() {
            if i == boid_idx {
                continue;
            }

            let d_sq = self.distance_squared(boid.x, boid.y, other.x, other.y);
            if d_sq > 0.0 && d_sq < SEPARATION_RADIUS * SEPARATION_RADIUS {
                let dx = self.wrap_distance(boid.x, other.x, self.sim_w);
                let dy = self.wrap_distance(boid.y, other.y, self.sim_h);
                let d = d_sq.sqrt();
                steer_x += dx / d;
                steer_y += dy / d;
                count += 1;
            }
        }

        if count > 0 {
            steer_x /= count as f64;
            steer_y /= count as f64;
        }

        (steer_x, steer_y)
    }

    fn alignment(&self, boid_idx: usize) -> (f64, f64) {
        let boid = &self.boids[boid_idx];
        let mut avg_vx = 0.0;
        let mut avg_vy = 0.0;
        let mut count = 0;

        for (i, other) in self.boids.iter().enumerate() {
            if i == boid_idx {
                continue;
            }

            let d_sq = self.distance_squared(boid.x, boid.y, other.x, other.y);
            if d_sq < ALIGNMENT_RADIUS * ALIGNMENT_RADIUS {
                avg_vx += other.vx;
                avg_vy += other.vy;
                count += 1;
            }
        }

        if count > 0 {
            avg_vx /= count as f64;
            avg_vy /= count as f64;
            let steer_x = avg_vx - boid.vx;
            let steer_y = avg_vy - boid.vy;
            (steer_x, steer_y)
        } else {
            (0.0, 0.0)
        }
    }

    fn cohesion(&self, boid_idx: usize) -> (f64, f64) {
        let boid = &self.boids[boid_idx];
        let mut avg_x = 0.0;
        let mut avg_y = 0.0;
        let mut count = 0;

        for (i, other) in self.boids.iter().enumerate() {
            if i == boid_idx {
                continue;
            }

            let d_sq = self.distance_squared(boid.x, boid.y, other.x, other.y);
            if d_sq < COHESION_RADIUS * COHESION_RADIUS {
                let dx = self.wrap_distance(other.x, boid.x, self.sim_w);
                let dy = self.wrap_distance(other.y, boid.y, self.sim_h);
                avg_x += boid.x + dx;
                avg_y += boid.y + dy;
                count += 1;
            }
        }

        if count > 0 {
            avg_x /= count as f64;
            avg_y /= count as f64;
            let steer_x = self.wrap_distance(avg_x, boid.x, self.sim_w);
            let steer_y = self.wrap_distance(avg_y, boid.y, self.sim_h);
            (steer_x, steer_y)
        } else {
            (0.0, 0.0)
        }
    }

    fn limit_force(&self, x: f64, y: f64) -> (f64, f64) {
        let mag_sq = x * x + y * y;
        if mag_sq > MAX_FORCE * MAX_FORCE {
            let mag = mag_sq.sqrt();
            (x / mag * MAX_FORCE, y / mag * MAX_FORCE)
        } else {
            (x, y)
        }
    }

    fn get_arrow_char(&self, heading: f64) -> char {
        let angle = (heading + TAU) % TAU;
        let octant = ((angle / TAU * 8.0 + 0.5) as usize) % 8;
        match octant {
            0 => '→',
            1 => '↗',
            2 => '↑',
            3 => '↖',
            4 => '←',
            5 => '↙',
            6 => '↓',
            7 => '↘',
            _ => '•',
        }
    }
}

impl Scene for BoidsScene {
    fn init(&mut self, width: usize, height: usize, mode: RenderMode) {
        self.base.init(width, height, mode);
        self.sim_w = self.base.pixel_width as f64;
        self.sim_h = self.base.pixel_height as f64;

        // Scale number of boids based on screen area
        let area = self.base.pixel_width * self.base.pixel_height;
        let num_boids = (area / 100).clamp(150, 300);

        self.boids.clear();
        let mut rng = rand::thread_rng();
        for _ in 0..num_boids {
            let x = rng.gen::<f64>() * self.sim_w;
            let y = rng.gen::<f64>() * self.sim_h;
            self.boids.push(Boid::new(x, y));
        }
    }

    fn update(&mut self, dt: f64, _palette: &Palette, _brightness: f64) {
        if self.boids.is_empty() {
            return;
        }

        // Compute forces for all boids
        let mut forces: Vec<(f64, f64)> = Vec::with_capacity(self.boids.len());

        for i in 0..self.boids.len() {
            let (sep_x, sep_y) = self.separation(i);
            let (ali_x, ali_y) = self.alignment(i);
            let (coh_x, coh_y) = self.cohesion(i);

            let fx = sep_x * SEPARATION_WEIGHT + ali_x * ALIGNMENT_WEIGHT + coh_x * COHESION_WEIGHT;
            let fy = sep_y * SEPARATION_WEIGHT + ali_y * ALIGNMENT_WEIGHT + coh_y * COHESION_WEIGHT;

            let (fx_limited, fy_limited) = self.limit_force(fx, fy);
            forces.push((fx_limited, fy_limited));
        }

        // Apply forces and update positions
        let width = self.sim_w;
        let height = self.sim_h;
        for (boid, (fx, fy)) in self.boids.iter_mut().zip(forces.iter()) {
            boid.vx += fx * dt;
            boid.vy += fy * dt;

            let mag_sq = boid.vx * boid.vx + boid.vy * boid.vy;
            if mag_sq > MAX_SPEED * MAX_SPEED {
                let mag = mag_sq.sqrt();
                boid.vx = boid.vx / mag * MAX_SPEED;
                boid.vy = boid.vy / mag * MAX_SPEED;
            }

            boid.x += boid.vx * dt;
            boid.y += boid.vy * dt;

            if boid.x < 0.0 {
                boid.x += width;
            } else if boid.x >= width {
                boid.x -= width;
            }
            if boid.y < 0.0 {
                boid.y += height;
            } else if boid.y >= height {
                boid.y -= height;
            }
        }
    }

    fn render(&self, buffer: &mut FrameBuffer, palette: &Palette, brightness: f64) {
        let bg = palette.bg_color(brightness);

        match self.base.mode {
            RenderMode::Braille => {
                let mut canvas = BrailleCanvas::new(buffer.width, buffer.height);
                canvas.set_bg(bg);

                for boid in &self.boids {
                    let px = boid.x as usize;
                    let py = boid.y as usize;

                    if px < canvas.pixel_width && py < canvas.pixel_height {
                        // Color based on heading
                        let heading = boid.heading();
                        let t = ((heading + TAU) % TAU) / TAU;
                        let color = palette.sample(t, brightness);

                        // Draw the boid as a dot
                        canvas.set_pixel_colored(px, py, color);

                        // Draw a short tail (2-3 pixels in opposite direction)
                        let speed = boid.speed();
                        if speed > 1.0 {
                            let tail_length = 3.0;
                            let norm_vx = -boid.vx / speed;
                            let norm_vy = -boid.vy / speed;

                            let tail_x = boid.x + norm_vx * tail_length;
                            let tail_y = boid.y + norm_vy * tail_length;

                            if (tail_x as usize) < canvas.pixel_width
                                && (tail_y as usize) < canvas.pixel_height
                            {
                                canvas.draw_line(px as f64, py as f64, tail_x, tail_y, color);
                            }
                        }
                    }
                }

                canvas.blit(buffer);
            }
            RenderMode::Block | RenderMode::Ascii => {
                buffer.clear_back_with_bg(bg);

                for boid in &self.boids {
                    let x = boid.x as usize;
                    let y = boid.y as usize;

                    if x < buffer.width && y < buffer.height {
                        let heading = boid.heading();
                        let t = ((heading + TAU) % TAU) / TAU;
                        let color = palette.sample(t, brightness);

                        let ch = if matches!(self.base.mode, RenderMode::Ascii) {
                            self.get_arrow_char(heading)
                        } else {
                            '●'
                        };

                        buffer.set(x, y, Cell { ch, fg: color, bg });
                    }
                }
            }
        }
    }

    fn resize(&mut self, width: usize, height: usize) {
        let old_width = self.sim_w;
        let old_height = self.sim_h;

        self.base.init(width, height, self.base.mode);
        self.sim_w = self.base.pixel_width as f64;
        self.sim_h = self.base.pixel_height as f64;

        // Scale boid positions
        for boid in &mut self.boids {
            boid.x = (boid.x / old_width) * self.sim_w;
            boid.y = (boid.y / old_height) * self.sim_h;
        }

        // Adjust number of boids for new area
        let area = self.base.pixel_width * self.base.pixel_height;
        let target_boids = (area / 100).clamp(150, 300);

        if self.boids.len() < target_boids {
            let mut rng = rand::thread_rng();
            while self.boids.len() < target_boids {
                let x = rng.gen::<f64>() * self.sim_w;
                let y = rng.gen::<f64>() * self.sim_h;
                self.boids.push(Boid::new(x, y));
            }
        } else if self.boids.len() > target_boids {
            self.boids.truncate(target_boids);
        }
    }

    fn name(&self) -> &str {
        "boids"
    }

    fn description(&self) -> &str {
        "Flocking simulation (separation, alignment, cohesion)"
    }
}

inventory::submit! {
    crate::scene::SceneEntry { factory: || Box::new(BoidsScene::new()) }
}
