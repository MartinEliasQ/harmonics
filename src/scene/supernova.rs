use crate::color::palettes::Palette;
use crate::color::utils::{lerp_color, rgb};
use crate::renderer::braille::BrailleCanvas;
use crate::renderer::buffer::{Cell, FrameBuffer};
use crate::scene::base::SceneBase;
use crate::scene::{RenderMode, Scene};
use crossterm::style::Color;
use rand::Rng;
use std::f64::consts::TAU;

// --- Phase timing (seconds) ---

const STAR_END: f64 = 12.0;
const COLLAPSE_END: f64 = 14.0;
const EXPLOSION_END: f64 = 22.0;
const FORMATION_END: f64 = 35.0;
const CYCLE_DURATION: f64 = 90.0;

// --- Structs ---

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    Star,
    Collapse,
    Explosion,
    Formation,
    BlackHole,
}

#[derive(Clone)]
struct BgStar {
    x: f64,
    y: f64,
    brightness: f64,
    twinkle_phase: f64,
}

#[derive(Clone)]
struct Debris {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    brightness: f64,
    age: f64,
    lifetime: f64,
    orbit_radius: f64,
    orbit_angle: f64,
}

#[derive(Clone)]
struct DiskParticle {
    angle: f64,
    radius: f64,
    speed: f64,
    brightness: f64,
    width_offset: f64,
}

struct Shockwave {
    radius: f64,
    speed: f64,
    brightness: f64,
    width: f64,
}

// --- Scene ---

pub struct SupernovaScene {
    base: SceneBase,
    phase: Phase,

    bg_stars: Vec<BgStar>,
    debris: Vec<Debris>,
    disk_particles: Vec<DiskParticle>,
    shockwaves: Vec<Shockwave>,

    // Star properties
    star_radius: f64,
    star_pulse_phase: f64,

    // Explosion flash
    flash_brightness: f64,

    // Black hole
    event_horizon_radius: f64,
    disk_tilt: f64, // ~25 degrees in radians
}

impl SupernovaScene {
    pub fn new() -> Self {
        Self {
            base: SceneBase::new(),
            phase: Phase::Star,
            bg_stars: Vec::new(),
            debris: Vec::new(),
            disk_particles: Vec::new(),
            shockwaves: Vec::new(),
            star_radius: 8.0,
            star_pulse_phase: 0.0,
            flash_brightness: 0.0,
            event_horizon_radius: 6.0,
            disk_tilt: 25.0_f64.to_radians(),
        }
    }

    fn current_phase(&self) -> Phase {
        let t = self.base.time % CYCLE_DURATION;
        if t < STAR_END {
            Phase::Star
        } else if t < COLLAPSE_END {
            Phase::Collapse
        } else if t < EXPLOSION_END {
            Phase::Explosion
        } else if t < FORMATION_END {
            Phase::Formation
        } else {
            Phase::BlackHole
        }
    }

    fn phase_progress(&self) -> f64 {
        let t = self.base.time % CYCLE_DURATION;
        match self.phase {
            Phase::Star => t / STAR_END,
            Phase::Collapse => (t - STAR_END) / (COLLAPSE_END - STAR_END),
            Phase::Explosion => (t - COLLAPSE_END) / (EXPLOSION_END - COLLAPSE_END),
            Phase::Formation => (t - EXPLOSION_END) / (FORMATION_END - EXPLOSION_END),
            Phase::BlackHole => (t - FORMATION_END) / (CYCLE_DURATION - FORMATION_END),
        }
    }

    fn spawn_bg_stars(&mut self) {
        let mut rng = rand::thread_rng();
        self.bg_stars.clear();
        let count = (self.base.pixel_width * self.base.pixel_height) / 400;
        for _ in 0..count {
            self.bg_stars.push(BgStar {
                x: rng.gen::<f64>() * self.base.pixel_width as f64,
                y: rng.gen::<f64>() * self.base.pixel_height as f64,
                brightness: rng.gen_range(0.15..0.6),
                twinkle_phase: rng.gen::<f64>() * TAU,
            });
        }
    }

    fn spawn_debris(&mut self) {
        let mut rng = rand::thread_rng();
        let (cx, cy) = self.base.center();
        self.debris.clear();
        let count = 120;
        for _ in 0..count {
            let angle = rng.gen::<f64>() * TAU;
            let speed = 30.0 + rng.gen::<f64>() * 80.0;
            self.debris.push(Debris {
                x: cx,
                y: cy,
                vx: angle.cos() * speed,
                vy: angle.sin() * speed,
                brightness: rng.gen_range(0.5..1.0),
                age: 0.0,
                lifetime: rng.gen_range(8.0..20.0),
                orbit_radius: rng.gen_range(15.0..50.0),
                orbit_angle: angle,
            });
        }
    }

    fn spawn_disk_particles(&mut self) {
        let mut rng = rand::thread_rng();
        self.disk_particles.clear();
        let count = 200;
        for _ in 0..count {
            let r = 12.0 + rng.gen::<f64>() * 40.0;
            self.disk_particles.push(DiskParticle {
                angle: rng.gen::<f64>() * TAU,
                radius: r,
                speed: 1.5 / r.sqrt(), // Keplerian: inner orbits faster
                brightness: rng.gen_range(0.3..1.0),
                width_offset: rng.gen_range(-1.0..1.0),
            });
        }
    }

    fn update_star(&mut self, dt: f64) {
        self.star_pulse_phase += dt * 2.5;
        let progress = self.phase_progress();
        // Star gradually brightens toward end
        self.star_radius = 8.0 + 2.0 * (self.star_pulse_phase).sin() + progress * 3.0;
    }

    fn update_collapse(&mut self, dt: f64) {
        let progress = self.phase_progress();
        // Core shrinks rapidly, brightness spikes
        self.star_radius = (8.0 * (1.0 - progress * 0.7)).max(2.0);
        self.flash_brightness = progress * 0.5;
        self.star_pulse_phase += dt * 8.0; // faster pulsing
    }

    fn update_explosion(&mut self, dt: f64) {
        let progress = self.phase_progress();

        // Flash peaks at start then fades
        if progress < 0.15 {
            self.flash_brightness = 0.5 + progress / 0.15 * 0.5;
        } else {
            self.flash_brightness = (1.0 - (progress - 0.15) / 0.85).max(0.0) * 0.6;
        }

        // Spawn shockwaves at specific moments
        if self.shockwaves.is_empty() {
            self.shockwaves.push(Shockwave {
                radius: 2.0,
                speed: 60.0,
                brightness: 1.0,
                width: 4.0,
            });
        }
        if progress > 0.3 && self.shockwaves.len() < 2 {
            self.shockwaves.push(Shockwave {
                radius: 2.0,
                speed: 40.0,
                brightness: 0.7,
                width: 6.0,
            });
        }

        // Spawn debris at start of explosion
        if self.debris.is_empty() {
            self.spawn_debris();
        }

        // Update shockwaves
        for sw in self.shockwaves.iter_mut() {
            sw.radius += sw.speed * dt;
            sw.brightness *= 0.98_f64.powf(dt * 60.0);
            sw.width += dt * 2.0;
        }
        self.shockwaves.retain(|sw| sw.brightness > 0.02);

        // Update debris — expanding outward
        for d in self.debris.iter_mut() {
            d.age += dt;
            d.x += d.vx * dt;
            d.y += d.vy * dt;
            // Slow down over time
            d.vx *= 0.995_f64.powf(dt * 60.0);
            d.vy *= 0.995_f64.powf(dt * 60.0);
            d.brightness = (1.0 - d.age / d.lifetime).max(0.0);
        }

        // Star shrinks to nothing
        self.star_radius = (3.0 * (1.0 - progress)).max(0.0);
    }

    fn update_formation(&mut self, dt: f64) {
        let progress = self.phase_progress();
        let (cx, cy) = self.base.center();

        self.flash_brightness = 0.0;

        // Spawn disk particles when transitioning
        if self.disk_particles.is_empty() {
            self.spawn_disk_particles();
        }

        // Debris transitions to orbital motion
        for d in self.debris.iter_mut() {
            d.age += dt;
            let orbit_pull = progress.min(1.0);

            // Target orbital position
            d.orbit_angle += dt * 1.5 / d.orbit_radius.sqrt();
            let target_x = cx + d.orbit_radius * d.orbit_angle.cos();
            let target_y = cy + d.orbit_radius * d.orbit_angle.sin() * self.disk_tilt.sin();

            // Interpolate toward orbit
            d.x += (target_x - d.x) * orbit_pull * dt * 2.0 + d.vx * (1.0 - orbit_pull) * dt;
            d.y += (target_y - d.y) * orbit_pull * dt * 2.0 + d.vy * (1.0 - orbit_pull) * dt;
            d.vx *= 0.95_f64.powf(dt * 60.0);
            d.vy *= 0.95_f64.powf(dt * 60.0);
            d.brightness = (0.6 * (1.0 - d.age / d.lifetime).max(0.0)).max(0.1);
        }
        self.debris.retain(|d| d.age < d.lifetime);

        // Disk particles start appearing
        for dp in self.disk_particles.iter_mut() {
            dp.angle += dp.speed * dt * 60.0;
        }

        // Event horizon grows
        self.event_horizon_radius = 2.0 + progress * 4.0;

        // Shockwaves continue expanding and fading
        for sw in self.shockwaves.iter_mut() {
            sw.radius += sw.speed * dt * 0.5;
            sw.brightness *= 0.96_f64.powf(dt * 60.0);
        }
        self.shockwaves.retain(|sw| sw.brightness > 0.01);
    }

    fn update_black_hole(&mut self, dt: f64) {
        self.flash_brightness = 0.0;
        self.event_horizon_radius = 6.0;

        // Disk particles orbit
        for dp in self.disk_particles.iter_mut() {
            dp.angle += dp.speed * dt * 60.0;
        }

        // Any remaining debris fades
        for d in self.debris.iter_mut() {
            d.age += dt;
            d.brightness *= 0.98_f64.powf(dt * 60.0);
        }
        self.debris.retain(|d| d.brightness > 0.01);

        // Shockwaves gone
        self.shockwaves.clear();
    }

    fn render_braille(&self, buffer: &mut FrameBuffer, palette: &Palette, brightness: f64) {
        let mut canvas = BrailleCanvas::new(self.base.width, self.base.height);
        let bg = palette.bg_color(brightness * 0.3);
        canvas.set_bg(bg);

        let pw = canvas.pixel_width;
        let ph = canvas.pixel_height;
        let (cx, cy) = self.base.center();

        // Layer 1: Background star field
        for star in &self.bg_stars {
            let sx = star.x as usize;
            let sy = star.y as usize;
            if sx < pw && sy < ph {
                let twinkle = 0.5 + 0.5 * (self.base.time * 1.5 + star.twinkle_phase).sin();
                let b = star.brightness * twinkle;

                // Gravitational lensing: displace stars near black hole
                if self.phase == Phase::BlackHole || self.phase == Phase::Formation {
                    let dx = star.x - cx;
                    let dy = star.y - cy;
                    let d = (dx * dx + dy * dy).sqrt();
                    let eh = self.event_horizon_radius * 2.5;
                    if d < eh && d > self.event_horizon_radius {
                        // Push stars outward (lensing effect)
                        let push = 1.0 + (eh - d) / d * 0.5;
                        let lx = (cx + dx * push) as usize;
                        let ly = (cy + dy * push) as usize;
                        if lx < pw && ly < ph && b > 0.15 {
                            let color = palette.sample(0.8, brightness * b);
                            canvas.set_pixel_colored(lx, ly, color);
                        }
                        continue; // Skip normal drawing
                    }
                    if d <= self.event_horizon_radius {
                        continue; // Swallowed by black hole
                    }
                }

                if b > 0.15 {
                    let color = palette.sample(0.7 + b * 0.3, brightness * b);
                    canvas.set_pixel_colored(sx, sy, color);
                }
            }
        }

        // Layer 2: Nebula (subtle noise background during/after explosion)
        if self.phase == Phase::Explosion
            || self.phase == Phase::Formation
            || self.phase == Phase::BlackHole
        {
            let nebula_alpha = match self.phase {
                Phase::Explosion => self.phase_progress() * 0.3,
                Phase::Formation => 0.3 - self.phase_progress() * 0.1,
                Phase::BlackHole => 0.2 * (1.0 - self.phase_progress() * 0.5),
                _ => 0.0,
            };
            if nebula_alpha > 0.02 {
                // Simple pseudo-noise using sin combinations
                let step = 4; // Sample every N pixels for performance
                for py in (0..ph).step_by(step) {
                    for px in (0..pw).step_by(step) {
                        let nx = px as f64 * 0.03 + self.base.time * 0.1;
                        let ny = py as f64 * 0.03 + self.base.time * 0.05;
                        let n = ((nx.sin() * 2.3 + ny.cos() * 1.7 + (nx * 0.5 + ny * 0.7).sin())
                            * 0.3
                            + 0.5)
                            .clamp(0.0, 1.0);
                        if n * nebula_alpha > 0.05 {
                            let color = palette.sample(n * 0.4, brightness * nebula_alpha * n);
                            canvas.set_pixel_colored(px, py, color);
                        }
                    }
                }
            }
        }

        // Layer 3: Shockwaves
        if !self.shockwaves.is_empty() {
            let step = 2;
            for py in (0..ph).step_by(step) {
                for px in (0..pw).step_by(step) {
                    let dx = px as f64 - cx;
                    let dy = py as f64 - cy;
                    let d = (dx * dx + dy * dy).sqrt();

                    for sw in &self.shockwaves {
                        let ring_dist = (d - sw.radius).abs();
                        let glow =
                            (-ring_dist * ring_dist / (sw.width * sw.width)).exp() * sw.brightness;
                        if glow > 0.08 {
                            let t = (d / sw.radius).clamp(0.0, 1.0);
                            let color =
                                lerp_color((255, 200, 80), (200, 80, 30), t, brightness * glow);
                            canvas.set_pixel_colored(px, py, color);
                        }
                    }
                }
            }
        }

        // Layer 4: Light rays during explosion
        if self.phase == Phase::Explosion {
            let progress = self.phase_progress();
            let ray_intensity = if progress < 0.3 {
                progress / 0.3
            } else {
                (1.0 - (progress - 0.3) / 0.7).max(0.0)
            };

            if ray_intensity > 0.05 {
                let num_rays = 12;
                for i in 0..num_rays {
                    let base_angle = (i as f64 / num_rays as f64) * TAU + self.base.time * 0.3;
                    let ray_len = 30.0 + progress * 40.0;
                    let steps = ray_len as usize;
                    for s in 0..steps {
                        let t = s as f64 / steps as f64;
                        let r = 4.0 + t * ray_len;
                        let px = (cx + r * base_angle.cos()) as usize;
                        let py = (cy + r * base_angle.sin()) as usize;
                        if px < pw && py < ph {
                            let fade = (1.0 - t) * ray_intensity;
                            let color = rgb(255, 250, 220, brightness * fade * 0.6);
                            canvas.set_pixel_colored(px, py, color);
                        }
                    }
                }
            }
        }

        // Layer 5: Debris particles
        for d in &self.debris {
            if d.brightness > 0.03 {
                let px = d.x as usize;
                let py = d.y as usize;
                if px < pw && py < ph {
                    let color = lerp_color(
                        (255, 220, 150),
                        (200, 100, 40),
                        1.0 - d.brightness,
                        brightness * d.brightness,
                    );
                    canvas.set_pixel_colored(px, py, color);
                }
            }
        }

        // Layer 6: Accretion disk (the Interstellar money shot)
        if self.phase == Phase::Formation || self.phase == Phase::BlackHole {
            let disk_alpha = match self.phase {
                Phase::Formation => self.phase_progress(),
                Phase::BlackHole => 1.0,
                _ => 0.0,
            };

            if disk_alpha > 0.05 {
                let tilt_sin = self.disk_tilt.sin();

                for dp in &self.disk_particles {
                    let r = dp.radius;
                    let angle = dp.angle;

                    // Front disk arc (below center, visible part)
                    let screen_x = cx + r * angle.cos();
                    let front_y = cy + r * angle.sin() * tilt_sin;

                    // Doppler effect: approaching side brighter/bluer
                    let doppler = 0.7 + 0.3 * (-angle.sin()); // left side approaches
                    let b = dp.brightness * disk_alpha * doppler;

                    if b > 0.03 {
                        let px = screen_x as usize;
                        let py = front_y as usize;
                        // Width: spread particles vertically a bit
                        let w_spread = (dp.width_offset * 1.5 * tilt_sin) as i32;
                        for dw in -1..=1 {
                            let fy = (py as i32 + dw + w_spread) as usize;
                            if px < pw && fy < ph {
                                // Approaching side: more blue-white, receding: more orange
                                let approaching = (-angle.sin() * 0.5 + 0.5).clamp(0.0, 1.0);
                                let color = lerp_color(
                                    (200, 100, 40),  // dim/receding
                                    (255, 220, 150), // bright/approaching
                                    approaching * b,
                                    brightness * b,
                                );
                                canvas.set_pixel_colored(px, fy, color);
                            }
                        }
                    }

                    // Lensed arc (above center — light from back of disk bent over the top)
                    {
                        let lensed_y = cy - r * angle.sin().abs() * tilt_sin * 0.8;
                        let lens_b = b * 0.7; // lensed arc slightly dimmer
                        if lens_b > 0.03 {
                            let lpx = screen_x as usize;
                            let lpy = lensed_y as usize;
                            if lpx < pw && lpy < ph {
                                let color = lerp_color(
                                    (200, 100, 40),
                                    (255, 220, 150),
                                    0.5,
                                    brightness * lens_b,
                                );
                                canvas.set_pixel_colored(lpx, lpy, color);
                            }
                        }
                    }
                }
            }
        }

        // Layer 7: Central object (star or void)
        match self.phase {
            Phase::Star | Phase::Collapse => {
                let pulse = (self.star_pulse_phase.sin() * 0.3 + 1.0).max(0.5);
                let r = self.star_radius;
                let r2 = r * r;

                // Glow corona (larger radius)
                let corona_r = r * 3.0;
                let corona_r2 = corona_r * corona_r;
                let step = 1;
                let min_x = (cx - corona_r - 2.0).max(0.0) as usize;
                let max_x = ((cx + corona_r + 2.0) as usize).min(pw);
                let min_y = (cy - corona_r - 2.0).max(0.0) as usize;
                let max_y = ((cy + corona_r + 2.0) as usize).min(ph);

                for py in (min_y..max_y).step_by(step) {
                    for px in (min_x..max_x).step_by(step) {
                        let dx = px as f64 - cx;
                        let dy = py as f64 - cy;
                        let d2 = dx * dx + dy * dy;

                        if d2 < r2 {
                            // Core: warm white
                            let core_b = pulse * brightness;
                            let color = rgb(255, 250, 240, core_b);
                            canvas.set_pixel_colored(px, py, color);
                        } else if d2 < corona_r2 {
                            // Corona: yellow → orange falloff
                            let d = d2.sqrt();
                            let falloff = 1.0 / (1.0 + (d - r) * (d - r) / (r * 0.5));
                            let t = ((d - r) / (corona_r - r)).clamp(0.0, 1.0);
                            let glow = falloff * pulse;
                            if glow > 0.05 {
                                let color = lerp_color(
                                    (255, 200, 100),
                                    (255, 120, 40),
                                    t,
                                    brightness * glow,
                                );
                                canvas.set_pixel_colored(px, py, color);
                            }
                        }
                    }
                }
            }
            Phase::Explosion => {
                // Shrinking bright core
                if self.star_radius > 0.5 {
                    let r = self.star_radius;
                    let r2 = r * r;
                    let min_x = (cx - r - 1.0).max(0.0) as usize;
                    let max_x = ((cx + r + 1.0) as usize).min(pw);
                    let min_y = (cy - r - 1.0).max(0.0) as usize;
                    let max_y = ((cy + r + 1.0) as usize).min(ph);
                    for py in min_y..max_y {
                        for px in min_x..max_x {
                            let dx = px as f64 - cx;
                            let dy = py as f64 - cy;
                            if dx * dx + dy * dy < r2 {
                                let color = rgb(255, 255, 255, brightness);
                                canvas.set_pixel_colored(px, py, color);
                            }
                        }
                    }
                }
            }
            Phase::Formation | Phase::BlackHole => {
                // Black void
                let eh = self.event_horizon_radius;
                let eh2 = eh * eh;
                let photon_r = eh + 1.5;
                let photon_r2 = photon_r * photon_r;
                let photon_inner2 = (eh + 0.3) * (eh + 0.3);

                let min_x = (cx - photon_r - 2.0).max(0.0) as usize;
                let max_x = ((cx + photon_r + 2.0) as usize).min(pw);
                let min_y = (cy - photon_r - 2.0).max(0.0) as usize;
                let max_y = ((cy + photon_r + 2.0) as usize).min(ph);

                for py in min_y..max_y {
                    for px in min_x..max_x {
                        let dx = px as f64 - cx;
                        let dy = py as f64 - cy;
                        let d2 = dx * dx + dy * dy;

                        if d2 < eh2 {
                            // Pure black void — draw nothing (or bg)
                            // We need to actively blank it since other layers may have drawn here
                            // We'll handle this by drawing a black pixel
                            canvas.set_pixel_colored(px, py, Color::Rgb { r: 0, g: 0, b: 0 });
                        } else if d2 < photon_r2 && d2 > photon_inner2 {
                            // Photon ring: thin bright ring
                            let d = d2.sqrt();
                            let ring_mid = eh + 0.9;
                            let ring_dist = (d - ring_mid).abs();
                            let ring_glow = (-ring_dist * ring_dist / 0.3).exp();
                            if ring_glow > 0.1 {
                                let color = rgb(200, 220, 255, brightness * ring_glow);
                                canvas.set_pixel_colored(px, py, color);
                            }
                        }
                    }
                }
            }
        }

        // Layer 8: Photon ring enhancement (drawn after void to ensure visibility)
        // Already handled in Layer 7

        // Layer 9: Global flash
        if self.flash_brightness > 0.05 {
            // Flash is handled by brightening existing pixels — we simulate by
            // adding sparse white dots proportional to flash
            let mut rng = rand::thread_rng();
            let flash_density = (self.flash_brightness * 0.3).min(0.25);
            let step = if self.flash_brightness > 0.8 { 2 } else { 4 };
            for py in (0..ph).step_by(step) {
                for px in (0..pw).step_by(step) {
                    if rng.gen::<f64>() < flash_density {
                        let color = rgb(255, 255, 255, brightness * self.flash_brightness * 0.5);
                        canvas.set_pixel_colored(px, py, color);
                    }
                }
            }
        }

        canvas.blit(buffer);
    }

    fn render_block(&self, buffer: &mut FrameBuffer, palette: &Palette, brightness: f64) {
        let bg = palette.bg_color(brightness * 0.3);
        buffer.clear_back_with_bg(bg);

        let tw = self.base.width;
        let th = self.base.height;
        let cx = tw as f64 / 2.0;
        let cy = th as f64 / 2.0;

        // Background stars
        for star in &self.bg_stars {
            // Map pixel coords to terminal coords
            let sx = (star.x * tw as f64 / self.base.pixel_width as f64) as usize;
            let sy = (star.y * th as f64 / self.base.pixel_height as f64) as usize;
            if sx < tw && sy < th {
                let twinkle = 0.5 + 0.5 * (self.base.time * 1.5 + star.twinkle_phase).sin();
                let b = star.brightness * twinkle;
                if b > 0.2 {
                    let color = palette.sample(0.7 + b * 0.3, brightness * b);
                    let ch = if b > 0.5 { '\u{2593}' } else { '\u{2591}' };
                    buffer.set(sx, sy, Cell { ch, fg: color, bg });
                }
            }
        }

        // Central object
        match self.phase {
            Phase::Star | Phase::Collapse => {
                let r = self.star_radius * tw as f64 / self.base.pixel_width as f64;
                let pulse = (self.star_pulse_phase.sin() * 0.3 + 1.0).max(0.5);
                for y in 0..th {
                    for x in 0..tw {
                        let dx = x as f64 - cx;
                        let dy = y as f64 - cy;
                        let d = (dx * dx + dy * dy).sqrt();
                        if d < r {
                            let color = rgb(255, 250, 240, brightness * pulse);
                            buffer.set(
                                x,
                                y,
                                Cell {
                                    ch: '\u{2588}',
                                    fg: color,
                                    bg,
                                },
                            );
                        } else if d < r * 2.5 {
                            let falloff = 1.0 / (1.0 + (d - r) * (d - r));
                            if falloff > 0.1 {
                                let color = lerp_color(
                                    (255, 200, 100),
                                    (255, 120, 40),
                                    (d - r) / (r * 1.5),
                                    brightness * falloff * pulse,
                                );
                                let ch = if falloff > 0.5 {
                                    '\u{2593}'
                                } else {
                                    '\u{2592}'
                                };
                                buffer.set(x, y, Cell { ch, fg: color, bg });
                            }
                        }
                    }
                }
            }
            Phase::Explosion => {
                // Shockwaves
                for y in 0..th {
                    for x in 0..tw {
                        let dx = x as f64 - cx;
                        let dy = y as f64 - cy;
                        let d = (dx * dx + dy * dy).sqrt();
                        for sw in &self.shockwaves {
                            let sw_r = sw.radius * tw as f64 / self.base.pixel_width as f64;
                            let sw_w = sw.width * tw as f64 / self.base.pixel_width as f64;
                            let ring_dist = (d - sw_r).abs();
                            let glow =
                                (-ring_dist * ring_dist / (sw_w * sw_w)).exp() * sw.brightness;
                            if glow > 0.1 {
                                let color = lerp_color(
                                    (255, 200, 80),
                                    (200, 80, 30),
                                    d / sw_r.max(1.0),
                                    brightness * glow,
                                );
                                let ch = if glow > 0.6 { '\u{2588}' } else { '\u{2592}' };
                                buffer.set(x, y, Cell { ch, fg: color, bg });
                            }
                        }
                    }
                }
            }
            Phase::Formation | Phase::BlackHole => {
                let eh = self.event_horizon_radius * tw as f64 / self.base.pixel_width as f64;
                // Disk + void
                for y in 0..th {
                    for x in 0..tw {
                        let dx = x as f64 - cx;
                        let dy = y as f64 - cy;
                        let d = (dx * dx + dy * dy).sqrt();
                        if d < eh {
                            buffer.set(
                                x,
                                y,
                                Cell {
                                    ch: '\u{2588}',
                                    fg: Color::Rgb { r: 0, g: 0, b: 0 },
                                    bg: Color::Rgb { r: 0, g: 0, b: 0 },
                                },
                            );
                        } else if d < eh + 1.0 {
                            let color = rgb(200, 220, 255, brightness * 0.8);
                            buffer.set(
                                x,
                                y,
                                Cell {
                                    ch: '\u{2588}',
                                    fg: color,
                                    bg,
                                },
                            );
                        }
                    }
                }

                // Disk particles
                let disk_alpha = if self.phase == Phase::Formation {
                    self.phase_progress()
                } else {
                    1.0
                };
                for dp in &self.disk_particles {
                    let r_term = dp.radius * tw as f64 / self.base.pixel_width as f64;
                    let sx = cx + r_term * dp.angle.cos();
                    let front_y = cy + r_term * dp.angle.sin() * self.disk_tilt.sin();
                    let b = dp.brightness * disk_alpha;
                    if b > 0.1 {
                        let px = sx as usize;
                        let py = front_y as usize;
                        if px < tw && py < th {
                            let color =
                                lerp_color((200, 100, 40), (255, 220, 150), b, brightness * b);
                            buffer.set(
                                px,
                                py,
                                Cell {
                                    ch: '\u{2593}',
                                    fg: color,
                                    bg,
                                },
                            );
                        }
                    }
                }
            }
        }

        // Debris
        for d in &self.debris {
            if d.brightness > 0.05 {
                let tx = (d.x * tw as f64 / self.base.pixel_width as f64) as usize;
                let ty = (d.y * th as f64 / self.base.pixel_height as f64) as usize;
                if tx < tw && ty < th {
                    let color = lerp_color(
                        (255, 220, 150),
                        (200, 100, 40),
                        1.0 - d.brightness,
                        brightness * d.brightness,
                    );
                    let ch = if d.brightness > 0.5 {
                        '\u{2593}'
                    } else {
                        '\u{2591}'
                    };
                    buffer.set(tx, ty, Cell { ch, fg: color, bg });
                }
            }
        }

        // Flash
        if self.flash_brightness > 0.1 {
            let mut rng = rand::thread_rng();
            let density = (self.flash_brightness * 0.2).min(0.15);
            for y in 0..th {
                for x in 0..tw {
                    if rng.gen::<f64>() < density {
                        let color = rgb(255, 255, 255, brightness * self.flash_brightness * 0.5);
                        buffer.set(
                            x,
                            y,
                            Cell {
                                ch: '\u{2591}',
                                fg: color,
                                bg,
                            },
                        );
                    }
                }
            }
        }
    }
}

impl Scene for SupernovaScene {
    fn name(&self) -> &str {
        "supernova"
    }

    fn description(&self) -> &str {
        "Supernova to black hole (Interstellar-style accretion disk)"
    }

    fn init(&mut self, width: usize, height: usize, mode: RenderMode) {
        self.base.init(width, height, mode);
        self.phase = Phase::Star;
        self.star_radius = 8.0;
        self.star_pulse_phase = 0.0;
        self.flash_brightness = 0.0;
        self.event_horizon_radius = 6.0;

        self.debris.clear();
        self.disk_particles.clear();
        self.shockwaves.clear();

        self.spawn_bg_stars();
        self.spawn_disk_particles(); // Pre-generate for Formation/BlackHole phases
    }

    fn update(&mut self, dt: f64, _palette: &Palette, _brightness: f64) {
        self.base.time += dt;
        let new_phase = self.current_phase();

        // Phase transition handling
        if new_phase != self.phase {
            self.phase = new_phase;
            match new_phase {
                Phase::Collapse => {
                    // Entering collapse from star
                }
                Phase::Explosion => {
                    self.shockwaves.clear();
                    self.debris.clear();
                }
                Phase::Formation => {
                    // Debris already exists from explosion
                    self.spawn_disk_particles();
                }
                Phase::BlackHole => {
                    // Disk particles already orbiting
                }
                Phase::Star => {
                    // Full cycle restart
                    self.star_radius = 8.0;
                    self.star_pulse_phase = 0.0;
                    self.flash_brightness = 0.0;
                    self.debris.clear();
                    self.shockwaves.clear();
                    self.spawn_disk_particles();
                }
            }
        }

        match self.phase {
            Phase::Star => self.update_star(dt),
            Phase::Collapse => self.update_collapse(dt),
            Phase::Explosion => self.update_explosion(dt),
            Phase::Formation => self.update_formation(dt),
            Phase::BlackHole => self.update_black_hole(dt),
        }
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
    crate::scene::SceneEntry { factory: || Box::new(SupernovaScene::new()) }
}
