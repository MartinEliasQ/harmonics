use crate::color::palettes::Palette;
use crate::renderer::braille::BrailleCanvas;
use crate::renderer::buffer::{Cell, FrameBuffer};
use crate::scene::base::SceneBase;
use crate::scene::{RenderMode, Scene};
use rand::Rng;
use std::f64::consts::PI;

/// A seed point for the Voronoi diagram with orbital motion
#[derive(Clone)]
struct VoronoiSeed {
    /// Current x position (in pixel coordinates)
    x: f64,
    /// Current y position (in pixel coordinates)
    y: f64,
    /// Center x of orbit
    orbit_cx: f64,
    /// Center y of orbit
    orbit_cy: f64,
    /// Radius of circular orbit
    orbit_radius: f64,
    /// Angular velocity (radians per second)
    angular_velocity: f64,
    /// Current angle on orbit
    angle: f64,
    /// Noise drift velocity x
    drift_vx: f64,
    /// Noise drift velocity y
    drift_vy: f64,
    /// Noise phase for smooth drift changes
    noise_phase: f64,
}

impl VoronoiSeed {
    fn new(x: f64, y: f64, rng: &mut impl Rng) -> Self {
        let orbit_radius = rng.gen_range(20.0..80.0);
        let angular_velocity = rng.gen_range(-0.3..0.3);
        let angle = rng.gen_range(0.0..2.0 * PI);

        VoronoiSeed {
            x,
            y,
            orbit_cx: x,
            orbit_cy: y,
            orbit_radius,
            angular_velocity,
            angle,
            drift_vx: rng.gen_range(-5.0..5.0),
            drift_vy: rng.gen_range(-5.0..5.0),
            noise_phase: rng.gen_range(0.0..100.0),
        }
    }

    fn update(&mut self, dt: f64, width: f64, height: f64) {
        // Update angle for orbital motion
        self.angle += self.angular_velocity * dt;
        if self.angle > 2.0 * PI {
            self.angle -= 2.0 * PI;
        } else if self.angle < 0.0 {
            self.angle += 2.0 * PI;
        }

        // Update noise phase for drift
        self.noise_phase += dt * 0.5;

        // Smooth drift changes using sine waves
        let drift_scale = 0.3;
        self.drift_vx = (self.noise_phase * 1.3).sin() * 8.0 * drift_scale;
        self.drift_vy = (self.noise_phase * 1.7).cos() * 8.0 * drift_scale;

        // Update orbit center with drift
        self.orbit_cx += self.drift_vx * dt;
        self.orbit_cy += self.drift_vy * dt;

        // Soft bounce orbit center off boundaries
        let margin = self.orbit_radius + 10.0;
        if self.orbit_cx < margin {
            self.orbit_cx = margin;
            self.drift_vx = self.drift_vx.abs();
        } else if self.orbit_cx > width - margin {
            self.orbit_cx = width - margin;
            self.drift_vx = -self.drift_vx.abs();
        }

        if self.orbit_cy < margin {
            self.orbit_cy = margin;
            self.drift_vy = self.drift_vy.abs();
        } else if self.orbit_cy > height - margin {
            self.orbit_cy = height - margin;
            self.drift_vy = -self.drift_vy.abs();
        }

        // Calculate position on orbit
        self.x = self.orbit_cx + self.orbit_radius * self.angle.cos();
        self.y = self.orbit_cy + self.orbit_radius * self.angle.sin();
    }
}

pub struct VoronoiScene {
    seeds: Vec<VoronoiSeed>,
    base: SceneBase,
}

impl VoronoiScene {
    pub fn new() -> Self {
        VoronoiScene {
            seeds: Vec::new(),
            base: SceneBase::new(),
        }
    }

    fn initialize_seeds(&mut self, num_seeds: usize) {
        let mut rng = rand::thread_rng();
        self.seeds.clear();

        for _ in 0..num_seeds {
            let x = rng.gen_range(0.0..self.base.pixel_width as f64);
            let y = rng.gen_range(0.0..self.base.pixel_height as f64);
            self.seeds.push(VoronoiSeed::new(x, y, &mut rng));
        }
    }

    /// Find the two nearest seeds to a point and return (nearest_idx, nearest_dist, second_nearest_dist)
    fn find_nearest_seeds(&self, x: f64, y: f64) -> (usize, f64, f64) {
        let mut nearest_idx = 0;
        let mut nearest_dist = f64::INFINITY;
        let mut second_nearest_dist = f64::INFINITY;

        for (i, seed) in self.seeds.iter().enumerate() {
            let dx = x - seed.x;
            let dy = y - seed.y;
            let dist = (dx * dx + dy * dy).sqrt();

            if dist < nearest_dist {
                second_nearest_dist = nearest_dist;
                nearest_dist = dist;
                nearest_idx = i;
            } else if dist < second_nearest_dist {
                second_nearest_dist = dist;
            }
        }

        (nearest_idx, nearest_dist, second_nearest_dist)
    }

    fn render_braille(&self, buffer: &mut FrameBuffer, palette: &Palette, brightness: f64) {
        let mut canvas = BrailleCanvas::new(self.base.width, self.base.height);
        let bg = palette.bg_color(brightness);
        canvas.set_bg(bg);

        // Render each pixel
        for py in 0..canvas.pixel_height {
            for px in 0..canvas.pixel_width {
                let (seed_idx, nearest_dist, second_nearest_dist) =
                    self.find_nearest_seeds(px as f64, py as f64);

                // Calculate if this is near a boundary
                let dist_ratio = if second_nearest_dist > 0.0 {
                    nearest_dist / second_nearest_dist
                } else {
                    0.0
                };

                let color = if dist_ratio > 0.92 {
                    // Cell boundary - bright edge color
                    palette.sample(0.5, brightness)
                } else {
                    // Region color based on seed index
                    let t = seed_idx as f64 / self.seeds.len() as f64;
                    palette.sample(t, brightness * 0.6)
                };

                canvas.set_pixel_colored(px, py, color);
            }
        }

        canvas.blit(buffer);
    }

    fn render_block(&self, buffer: &mut FrameBuffer, palette: &Palette, brightness: f64) {
        let bg = palette.bg_color(brightness);
        buffer.clear_back_with_bg(bg);

        // In block mode, each terminal cell is one pixel
        for y in 0..self.base.height {
            for x in 0..self.base.width {
                let (seed_idx, nearest_dist, second_nearest_dist) =
                    self.find_nearest_seeds(x as f64, y as f64);

                // Calculate if this is near a boundary
                let dist_ratio = if second_nearest_dist > 0.0 {
                    nearest_dist / second_nearest_dist
                } else {
                    0.0
                };

                let (ch, fg) = if dist_ratio > 0.92 {
                    // Cell boundary - solid block with bright color
                    ('█', palette.sample(0.5, brightness))
                } else {
                    // Region - shade based on distance to seed
                    let t = seed_idx as f64 / self.seeds.len() as f64;
                    let color = palette.sample(t, brightness * 0.6);

                    // Use distance for shading within the region
                    let normalized_dist = (nearest_dist / 20.0).min(1.0);
                    let ch = if normalized_dist < 0.2 {
                        '█'
                    } else if normalized_dist < 0.4 {
                        '▓'
                    } else if normalized_dist < 0.6 {
                        '▒'
                    } else if normalized_dist < 0.8 {
                        '░'
                    } else {
                        ' '
                    };

                    (ch, color)
                };

                buffer.set(x, y, Cell { ch, fg, bg });
            }
        }
    }

    fn render_ascii(&self, buffer: &mut FrameBuffer, palette: &Palette, brightness: f64) {
        let bg = palette.bg_color(brightness);
        buffer.clear_back_with_bg(bg);

        // ASCII mode uses characters for shading
        for y in 0..self.base.height {
            for x in 0..self.base.width {
                let (seed_idx, nearest_dist, second_nearest_dist) =
                    self.find_nearest_seeds(x as f64, y as f64);

                // Calculate if this is near a boundary
                let dist_ratio = if second_nearest_dist > 0.0 {
                    nearest_dist / second_nearest_dist
                } else {
                    0.0
                };

                let (ch, fg) = if dist_ratio > 0.92 {
                    // Cell boundary
                    ('#', palette.sample(0.5, brightness))
                } else {
                    // Region
                    let t = seed_idx as f64 / self.seeds.len() as f64;
                    let color = palette.sample(t, brightness * 0.6);

                    // Use distance for ASCII shading
                    let normalized_dist = (nearest_dist / 20.0).min(1.0);
                    let ch = if normalized_dist < 0.2 {
                        '@'
                    } else if normalized_dist < 0.4 {
                        '%'
                    } else if normalized_dist < 0.6 {
                        '+'
                    } else if normalized_dist < 0.8 {
                        '.'
                    } else {
                        ' '
                    };

                    (ch, color)
                };

                buffer.set(x, y, Cell { ch, fg, bg });
            }
        }
    }
}

impl Scene for VoronoiScene {
    fn init(&mut self, width: usize, height: usize, mode: RenderMode) {
        self.base.init(width, height, mode);

        // Initialize seeds (15 seeds works well for most terminal sizes)
        self.initialize_seeds(15);
    }

    fn update(&mut self, dt: f64, _palette: &Palette, _brightness: f64) {
        let width = self.base.pixel_width as f64;
        let height = self.base.pixel_height as f64;

        for seed in &mut self.seeds {
            seed.update(dt, width, height);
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
        let old_pixel_width = self.base.pixel_width;
        let old_pixel_height = self.base.pixel_height;

        self.base.width = width;
        self.base.height = height;

        // Update pixel dimensions
        if self.base.mode == RenderMode::Braille {
            self.base.pixel_width = width * 2;
            self.base.pixel_height = height * 4;
        } else {
            self.base.pixel_width = width;
            self.base.pixel_height = height;
        }

        // Scale seed positions to new dimensions
        let scale_x = self.base.pixel_width as f64 / old_pixel_width as f64;
        let scale_y = self.base.pixel_height as f64 / old_pixel_height as f64;

        for seed in &mut self.seeds {
            seed.x *= scale_x;
            seed.y *= scale_y;
            seed.orbit_cx *= scale_x;
            seed.orbit_cy *= scale_y;
        }
    }

    fn name(&self) -> &str {
        "voronoi"
    }

    fn description(&self) -> &str {
        "Animated Voronoi diagram (stained glass cells)"
    }
}

inventory::submit! {
    crate::scene::SceneEntry { factory: || Box::new(VoronoiScene::new()) }
}
