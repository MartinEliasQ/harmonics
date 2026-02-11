use crate::color::palettes::Palette;
use crate::color::utils::{lerp_color, rgb};
use crate::renderer::braille::BrailleCanvas;
use crate::renderer::buffer::{Cell, FrameBuffer};
use crate::scene::base::SceneBase;
use crate::scene::{RenderMode, Scene};
use rand::Rng;
use std::f64::consts::TAU;

// --- Structs ---

struct Ember {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    brightness: f64,
    phase: f64,
}

struct FlameParticle {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    brightness: f64,
    age: f64,
    lifetime: f64,
}

pub struct SauronScene {
    base: SceneBase,

    embers: Vec<Ember>,
    flames: Vec<FlameParticle>,

    scan_phase: f64,
    breath_phase: f64,
    eye_width: f64,
    eye_height: f64,
}

impl SauronScene {
    pub fn new() -> Self {
        Self {
            base: SceneBase::new(),
            embers: Vec::new(),
            flames: Vec::new(),
            scan_phase: 0.0,
            breath_phase: 0.0,
            eye_width: 30.0,
            eye_height: 14.0,
        }
    }

    fn spawn_embers(&mut self) {
        let mut rng = rand::thread_rng();
        self.embers.clear();
        let count = 60;
        for _ in 0..count {
            self.embers.push(Ember {
                x: rng.gen::<f64>() * self.base.pixel_width as f64,
                y: rng.gen::<f64>() * self.base.pixel_height as f64,
                vx: rng.gen_range(-2.0..2.0),
                vy: rng.gen_range(-30.0..-15.0),
                brightness: rng.gen_range(0.2..0.8),
                phase: rng.gen::<f64>() * TAU,
            });
        }
    }

    fn spawn_flame(&mut self) {
        let mut rng = rand::thread_rng();
        let (cx, cy) = self.base.center();
        let breath_scale = 1.0 + (self.breath_phase).sin() * 0.05;
        let ew = self.eye_width * breath_scale;

        // Spawn along the top edge of the eye
        let spawn_x = cx + rng.gen_range(-ew * 0.8..ew * 0.8);
        // Approximate the eye top edge y
        let dx = (spawn_x - cx) / ew;
        let squeeze = (1.0 - dx * dx).max(0.0).sqrt();
        let eh = self.eye_height * breath_scale;
        let spawn_y = cy - eh * squeeze + rng.gen_range(-1.0..1.0);

        self.flames.push(FlameParticle {
            x: spawn_x,
            y: spawn_y,
            vx: rng.gen_range(-8.0..8.0),
            vy: rng.gen_range(-80.0..-40.0),
            brightness: rng.gen_range(0.6..1.0),
            age: 0.0,
            lifetime: rng.gen_range(0.5..1.5),
        });
    }

    fn eye_distance(&self, px: f64, py: f64) -> f64 {
        // Normalized distance from eye center, 0 at center, ~1 at edge
        let (cx, cy) = self.base.center();
        let breath_scale = 1.0 + (self.breath_phase).sin() * 0.05;
        let ew = self.eye_width * breath_scale;
        let eh = self.eye_height * breath_scale;

        let dx = (px - cx) / ew;
        let dy = (py - cy) / eh;
        (dx * dx + dy * dy).sqrt()
    }

    fn render_braille(&self, buffer: &mut FrameBuffer, palette: &Palette, brightness: f64) {
        let mut canvas = BrailleCanvas::new(self.base.width, self.base.height);
        let bg_color = rgb(8, 4, 2, brightness);
        canvas.set_bg(bg_color);

        let pw = canvas.pixel_width;
        let ph = canvas.pixel_height;
        let (cx, cy) = self.base.center();
        let breath_scale = 1.0 + (self.breath_phase).sin() * 0.05;
        let ew = self.eye_width * breath_scale;
        let eh = self.eye_height * breath_scale;

        // Layer 1: Embers — sparse particles drifting upward
        for ember in &self.embers {
            let px = ember.x as usize;
            let py = ember.y as usize;
            if px < pw && py < ph && ember.brightness > 0.1 {
                let color =
                    palette.sample(0.4 + ember.brightness * 0.4, brightness * ember.brightness);
                canvas.set_pixel_colored(px, py, color);
            }
        }

        // Layer 2: Outer glow — gaussian falloff around eye center
        let glow_radius = ew * 2.0;
        let glow_radius_sq = glow_radius * glow_radius;
        let glow_pulse = 0.8 + 0.2 * (self.breath_phase).sin();
        let step = 3;
        for py in (0..ph).step_by(step) {
            for px in (0..pw).step_by(step) {
                let dx = px as f64 - cx;
                let dy = (py as f64 - cy) * (ew / eh); // Scale y to match eye aspect
                let d_sq = dx * dx + dy * dy;
                if d_sq < glow_radius_sq && d_sq > (ew * 0.5) * (ew * 0.5) {
                    let glow = (-d_sq / (glow_radius_sq * 0.25)).exp() * glow_pulse;
                    if glow > 0.03 {
                        let color = lerp_color(
                            (80, 20, 5),
                            (40, 8, 2),
                            (d_sq / glow_radius_sq).sqrt(),
                            brightness * glow * 0.6,
                        );
                        canvas.set_pixel_colored(px, py, color);
                    }
                }
            }
        }

        // Layer 3 + 4: Eye shape with iris fire
        let scan_offset = (self.scan_phase).sin() * ew * 0.3;
        let pupil_width = 2.0 + (self.breath_phase * 2.0).sin() * 0.5;

        // Bounding box for the eye
        let min_x = (cx - ew - 2.0).max(0.0) as usize;
        let max_x = ((cx + ew + 2.0) as usize).min(pw);
        let min_y = (cy - eh - 2.0).max(0.0) as usize;
        let max_y = ((cy + eh + 2.0) as usize).min(ph);

        for py in min_y..max_y {
            for px in min_x..max_x {
                let fpy = py as f64;
                let fpx = px as f64;

                let dx = (fpx - cx) / ew;
                let squeeze = (1.0 - dx * dx).max(0.0).sqrt();
                let effective_height = eh * squeeze;

                let inside = dx.abs() < 1.0 && (fpy - cy).abs() < effective_height;
                if !inside {
                    continue;
                }

                // Distance from edge (0 at edge, 1 at center)
                let edge_dist = if effective_height > 0.0 {
                    1.0 - (fpy - cy).abs() / effective_height
                } else {
                    0.0
                };

                // Layer 7: Bright rim — thin edge highlight
                if edge_dist < 0.12 {
                    let rim_intensity = (1.0 - edge_dist / 0.12) * glow_pulse;
                    let color = lerp_color(
                        (255, 180, 30),
                        (255, 240, 150),
                        rim_intensity,
                        brightness * rim_intensity * 0.8,
                    );
                    canvas.set_pixel_colored(px, py, color);
                    continue;
                }

                // Layer 5: Pupil slit
                let pupil_x = cx + scan_offset;
                let is_pupil = (fpx - pupil_x).abs() < pupil_width && edge_dist > 0.1;
                if is_pupil {
                    let color = rgb(5, 0, 0, brightness);
                    canvas.set_pixel_colored(px, py, color);
                    continue;
                }

                // Layer 4: Iris fire — swirling noise within eye bounds
                let dx_eye = fpx - cx;
                let dy_eye = fpy - cy;
                let angle = dy_eye.atan2(dx_eye);
                let d = self.eye_distance(fpx, fpy);

                let noise = (angle * 3.0 + self.base.time * 2.0).sin()
                    * (d * 5.0 - self.base.time * 3.0).sin();
                let noise2 = (angle * 5.0 - self.base.time * 1.5).sin()
                    * (d * 8.0 + self.base.time * 2.5).sin();
                let combined = (noise * 0.6 + noise2 * 0.4) * 0.5 + 0.5;

                // Brighter near pupil, darker near edges
                let radial_brightness = (1.0 - d * 0.8).max(0.2);
                let fire_intensity = combined * radial_brightness * glow_pulse;

                let color = if fire_intensity > 0.65 {
                    lerp_color(
                        (220, 100, 15),
                        (255, 180, 30),
                        (fire_intensity - 0.65) / 0.35,
                        brightness * fire_intensity,
                    )
                } else if fire_intensity > 0.35 {
                    lerp_color(
                        (160, 40, 5),
                        (220, 100, 15),
                        (fire_intensity - 0.35) / 0.3,
                        brightness * fire_intensity,
                    )
                } else {
                    rgb(
                        (160.0 * fire_intensity / 0.35) as u8,
                        (40.0 * fire_intensity / 0.35) as u8,
                        5,
                        brightness * fire_intensity.max(0.15),
                    )
                };
                canvas.set_pixel_colored(px, py, color);
            }
        }

        // Layer 6: Flame particles — ejected upward from eye top
        for flame in &self.flames {
            if flame.brightness > 0.05 {
                let px = flame.x as usize;
                let py = flame.y as usize;
                if px < pw && py < ph {
                    let life_frac = flame.age / flame.lifetime;
                    let color = lerp_color(
                        (255, 220, 80),
                        (200, 60, 10),
                        life_frac,
                        brightness * flame.brightness,
                    );
                    canvas.set_pixel_colored(px, py, color);
                    // Draw neighboring pixel for thickness
                    if px + 1 < pw {
                        canvas.set_pixel_colored(px + 1, py, color);
                    }
                }
            }
        }

        canvas.blit(buffer);
    }

    fn render_block(&self, buffer: &mut FrameBuffer, palette: &Palette, brightness: f64) {
        let bg = rgb(8, 4, 2, brightness);
        buffer.clear_back_with_bg(bg);

        let tw = self.base.width;
        let th = self.base.height;
        let cx = tw as f64 / 2.0;
        let cy = th as f64 / 2.0;
        let breath_scale = 1.0 + (self.breath_phase).sin() * 0.05;

        // Scale eye dimensions to terminal coords
        let ew = self.eye_width * breath_scale * tw as f64 / self.base.pixel_width as f64;
        let eh = self.eye_height * breath_scale * th as f64 / self.base.pixel_height as f64;
        let scan_offset = (self.scan_phase).sin() * ew * 0.3;
        let pupil_width_term = 0.8 + (self.breath_phase * 2.0).sin() * 0.2;
        let glow_pulse = 0.8 + 0.2 * (self.breath_phase).sin();

        // Embers
        for ember in &self.embers {
            let tx = (ember.x * tw as f64 / self.base.pixel_width as f64) as usize;
            let ty = (ember.y * th as f64 / self.base.pixel_height as f64) as usize;
            if tx < tw && ty < th && ember.brightness > 0.15 {
                let color =
                    palette.sample(0.4 + ember.brightness * 0.4, brightness * ember.brightness);
                let ch = if ember.brightness > 0.5 {
                    '\u{2593}'
                } else {
                    '\u{2591}'
                };
                buffer.set(tx, ty, Cell { ch, fg: color, bg });
            }
        }

        // Outer glow
        let glow_r = ew * 2.5;
        for y in 0..th {
            for x in 0..tw {
                let dx = x as f64 - cx;
                let dy = (y as f64 - cy) * (ew / eh.max(0.1));
                let d_sq = dx * dx + dy * dy;
                let glow_r_sq = glow_r * glow_r;
                if d_sq < glow_r_sq && d_sq > (ew * 0.5) * (ew * 0.5) {
                    let glow = (-d_sq / (glow_r_sq * 0.25)).exp() * glow_pulse;
                    if glow > 0.05 {
                        let color = lerp_color(
                            (80, 20, 5),
                            (40, 8, 2),
                            (d_sq / glow_r_sq).sqrt(),
                            brightness * glow * 0.6,
                        );
                        let ch = if glow > 0.3 { '\u{2592}' } else { '\u{2591}' };
                        buffer.set(x, y, Cell { ch, fg: color, bg });
                    }
                }
            }
        }

        // Eye + iris + pupil
        for y in 0..th {
            for x in 0..tw {
                let dx = (x as f64 - cx) / ew;
                let squeeze = (1.0 - dx * dx).max(0.0).sqrt();
                let effective_height = eh * squeeze;
                let inside = dx.abs() < 1.0 && (y as f64 - cy).abs() < effective_height;
                if !inside {
                    continue;
                }

                let edge_dist = if effective_height > 0.0 {
                    1.0 - (y as f64 - cy).abs() / effective_height
                } else {
                    0.0
                };

                // Rim
                if edge_dist < 0.15 {
                    let rim_intensity = (1.0 - edge_dist / 0.15) * glow_pulse;
                    let color = lerp_color(
                        (255, 180, 30),
                        (255, 240, 150),
                        rim_intensity,
                        brightness * rim_intensity * 0.8,
                    );
                    buffer.set(
                        x,
                        y,
                        Cell {
                            ch: '\u{2588}',
                            fg: color,
                            bg,
                        },
                    );
                    continue;
                }

                // Pupil
                let pupil_x = cx + scan_offset;
                if (x as f64 - pupil_x).abs() < pupil_width_term && edge_dist > 0.1 {
                    let color = rgb(5, 0, 0, brightness);
                    buffer.set(
                        x,
                        y,
                        Cell {
                            ch: '\u{2588}',
                            fg: color,
                            bg,
                        },
                    );
                    continue;
                }

                // Iris fire
                let dx_eye = x as f64 - cx;
                let dy_eye = y as f64 - cy;
                let angle = dy_eye.atan2(dx_eye);
                let d = ((dx_eye / ew).powi(2) + (dy_eye / eh).powi(2)).sqrt();

                let noise = (angle * 3.0 + self.base.time * 2.0).sin()
                    * (d * 5.0 - self.base.time * 3.0).sin();
                let combined = noise * 0.5 + 0.5;
                let radial_brightness = (1.0 - d * 0.8).max(0.2);
                let fire_intensity = combined * radial_brightness * glow_pulse;

                let color = if fire_intensity > 0.6 {
                    lerp_color(
                        (220, 100, 15),
                        (255, 180, 30),
                        (fire_intensity - 0.6) / 0.4,
                        brightness * fire_intensity,
                    )
                } else {
                    lerp_color(
                        (160, 40, 5),
                        (220, 100, 15),
                        fire_intensity / 0.6,
                        brightness * fire_intensity.max(0.15),
                    )
                };
                let ch = match (fire_intensity * 4.0) as u32 {
                    0 => '\u{2591}',
                    1 => '\u{2592}',
                    2 => '\u{2593}',
                    _ => '\u{2588}',
                };
                buffer.set(x, y, Cell { ch, fg: color, bg });
            }
        }

        // Flames
        for flame in &self.flames {
            if flame.brightness > 0.1 {
                let tx = (flame.x * tw as f64 / self.base.pixel_width as f64) as usize;
                let ty = (flame.y * th as f64 / self.base.pixel_height as f64) as usize;
                if tx < tw && ty < th {
                    let life_frac = flame.age / flame.lifetime;
                    let color = lerp_color(
                        (255, 220, 80),
                        (200, 60, 10),
                        life_frac,
                        brightness * flame.brightness,
                    );
                    let ch = if flame.brightness > 0.5 {
                        '\u{2593}'
                    } else {
                        '\u{2591}'
                    };
                    buffer.set(tx, ty, Cell { ch, fg: color, bg });
                }
            }
        }
    }
}

impl Scene for SauronScene {
    fn name(&self) -> &str {
        "sauron"
    }

    fn description(&self) -> &str {
        "Eye of Sauron (fiery eye with scanning pupil and flames)"
    }

    fn init(&mut self, width: usize, height: usize, mode: RenderMode) {
        self.base.init(width, height, mode);
        self.scan_phase = 0.0;
        self.breath_phase = 0.0;

        // Scale eye to terminal size — eye takes ~60% of width, ~50% of height
        self.eye_width = self.base.pixel_width as f64 * 0.30;
        self.eye_height = self.base.pixel_height as f64 * 0.25;

        self.flames.clear();
        self.spawn_embers();
    }

    fn update(&mut self, dt: f64, _palette: &Palette, _brightness: f64) {
        self.base.time += dt;

        // Scanning: ~8 second period
        self.scan_phase += dt * TAU / 8.0;

        // Breathing: ~4 second period
        self.breath_phase += dt * TAU / 4.0;

        // Update embers
        for ember in self.embers.iter_mut() {
            ember.y += ember.vy * dt;
            ember.x += (ember.phase + self.base.time).sin() * 3.0 * dt + ember.vx * dt;
            ember.brightness = (ember.brightness
                + (ember.phase + self.base.time * 2.0).sin() * dt * 0.5)
                .clamp(0.1, 0.9);

            // Wrap around when off screen
            if ember.y < -2.0 {
                let mut rng = rand::thread_rng();
                ember.y = self.base.pixel_height as f64 + rng.gen_range(0.0..10.0);
                ember.x = rng.gen::<f64>() * self.base.pixel_width as f64;
                ember.brightness = rng.gen_range(0.2..0.8);
            }
            // Wrap horizontal
            if ember.x < 0.0 {
                ember.x += self.base.pixel_width as f64;
            } else if ember.x >= self.base.pixel_width as f64 {
                ember.x -= self.base.pixel_width as f64;
            }
        }

        // Spawn flame particles (~40 active at a time)
        let target_flames = 40;
        let mut rng = rand::thread_rng();
        while self.flames.len() < target_flames {
            self.spawn_flame();
        }

        // Update flame particles
        for flame in self.flames.iter_mut() {
            flame.age += dt;
            flame.y += flame.vy * dt;
            flame.x += flame.vx * dt + rng.gen_range(-5.0..5.0) * dt; // turbulence
            flame.vx *= 0.98_f64.powf(dt * 60.0);
            flame.brightness = (1.0 - flame.age / flame.lifetime).max(0.0);
        }
        self.flames.retain(|f| f.age < f.lifetime);
    }

    fn render(&self, buffer: &mut FrameBuffer, palette: &Palette, brightness: f64) {
        match self.base.mode {
            RenderMode::Braille => self.render_braille(buffer, palette, brightness),
            RenderMode::Block | RenderMode::Ascii => self.render_block(buffer, palette, brightness),
        }
    }

    fn resize(&mut self, width: usize, height: usize) {
        self.init(width, height, self.base.mode);
    }
}

inventory::submit! {
    crate::scene::SceneEntry { factory: || Box::new(SauronScene::new()) }
}
