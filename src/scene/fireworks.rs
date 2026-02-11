use crate::color::palettes::Palette;
use crate::color::utils::hsl_to_rgb;
use crate::renderer::braille::BrailleCanvas;
use crate::renderer::buffer::{Cell, FrameBuffer};
use crate::scene::base::SceneBase;
use crate::scene::{RenderMode, Scene};
use crossterm::style::Color;
use rand::Rng;
use std::f64::consts::{PI, TAU};

// --- Skyline types ---

#[derive(Clone, Copy)]
enum SkylineType {
    City,
    Town,
    Desert,
}

impl SkylineType {
    fn cycle(self) -> Self {
        match self {
            SkylineType::City => SkylineType::Town,
            SkylineType::Town => SkylineType::Desert,
            SkylineType::Desert => SkylineType::City,
        }
    }
}

struct WindowLight {
    px: usize,
    py: usize,
    flicker_phase: f64,
}

struct Skyline {
    /// Height at each pixel-x column (in pixel coordinates, measured from bottom)
    heights: Vec<usize>,
    /// Window/light details
    lights: Vec<WindowLight>,
    skyline_type: SkylineType,
}

impl Skyline {
    fn generate(pixel_width: usize, pixel_height: usize, skyline_type: SkylineType) -> Self {
        let mut rng = rand::thread_rng();
        let zone_height = pixel_height / 5; // bottom 20%
        let base_y = pixel_height; // bottom edge in pixel coords

        let mut heights = vec![0usize; pixel_width];
        let mut lights = Vec::new();

        match skyline_type {
            SkylineType::City => {
                let num_buildings = 8 + rng.gen_range(0..8);
                let avg_width = pixel_width / (num_buildings + 2);

                let mut x = rng.gen_range(0..avg_width.max(1));
                for _ in 0..num_buildings {
                    let w = (avg_width / 2 + rng.gen_range(0..avg_width.max(1))).max(4);
                    let h = zone_height * 40 / 100 + rng.gen_range(0..zone_height * 40 / 100 + 1);
                    let x_end = (x + w).min(pixel_width);

                    for h_val in heights.iter_mut().take(x_end).skip(x) {
                        *h_val = h;
                    }

                    // Windows: grid pattern inside building
                    let win_spacing_x = 3;
                    let win_spacing_y = 4;
                    let mut wy = 3;
                    while wy < h.saturating_sub(2) {
                        let mut wx = x + 1;
                        while wx < x_end.saturating_sub(1) {
                            if rng.gen::<f64>() < 0.6 {
                                let py = base_y - wy;
                                if py < pixel_height {
                                    lights.push(WindowLight {
                                        px: wx,
                                        py,
                                        flicker_phase: rng.gen::<f64>() * TAU,
                                    });
                                }
                            }
                            wx += win_spacing_x;
                        }
                        wy += win_spacing_y;
                    }

                    x = x_end + rng.gen_range(1..avg_width.max(2) / 2 + 1);
                    if x >= pixel_width {
                        break;
                    }
                }
            }
            SkylineType::Town => {
                let num_houses = 15 + rng.gen_range(0..11);
                let avg_width = pixel_width / (num_houses + 2);

                let mut x = rng.gen_range(0..avg_width.max(1));
                let church_idx = rng.gen_range(num_houses / 3..2 * num_houses / 3 + 1);

                for i in 0..num_houses {
                    let is_church = i == church_idx;
                    let w = if is_church {
                        avg_width + rng.gen_range(0..3)
                    } else {
                        (avg_width / 2 + rng.gen_range(0..avg_width.max(1) / 2 + 1)).max(3)
                    };
                    let h = if is_church {
                        zone_height * 50 / 100 + rng.gen_range(0..zone_height * 20 / 100 + 1)
                    } else {
                        zone_height * 15 / 100 + rng.gen_range(0..zone_height * 20 / 100 + 1)
                    };
                    let x_end = (x + w).min(pixel_width);

                    // Simple peaked roof for houses
                    for (col, h_val) in heights.iter_mut().enumerate().take(x_end).skip(x) {
                        let dist_from_center =
                            ((col as f64 - (x + x_end) as f64 / 2.0).abs() * 2.0 / w.max(1) as f64)
                                .min(1.0);
                        let roof_h = if is_church {
                            h + ((1.0 - dist_from_center) * (h as f64 * 0.4)) as usize
                        } else {
                            h + ((1.0 - dist_from_center) * (h as f64 * 0.3)) as usize
                        };
                        *h_val = roof_h;
                    }

                    // Sparse windows
                    if rng.gen::<f64>() < 0.4 {
                        let wx = x + w / 2;
                        let wy = h / 2;
                        if wx < pixel_width {
                            let py = base_y - wy;
                            if py < pixel_height {
                                lights.push(WindowLight {
                                    px: wx,
                                    py,
                                    flicker_phase: rng.gen::<f64>() * TAU,
                                });
                            }
                        }
                    }

                    x = x_end + rng.gen_range(1..avg_width.max(2) / 2 + 2);
                    if x >= pixel_width {
                        break;
                    }
                }
            }
            SkylineType::Desert => {
                // Mesas
                let num_mesas = 2 + rng.gen_range(0..3);
                let mesa_width = pixel_width / (num_mesas * 2 + 1);
                for i in 0..num_mesas {
                    let cx = pixel_width * (2 * i + 1) / (2 * num_mesas);
                    let w = mesa_width + rng.gen_range(0..mesa_width / 2 + 1);
                    let h = zone_height * 20 / 100 + rng.gen_range(0..zone_height * 25 / 100 + 1);
                    let x_start = cx.saturating_sub(w / 2);
                    let x_end = (cx + w / 2).min(pixel_width);
                    for h_val in heights.iter_mut().take(x_end).skip(x_start) {
                        *h_val = h;
                    }
                }

                // Cacti
                let num_cacti = 5 + rng.gen_range(0..6);
                for _ in 0..num_cacti {
                    let cx = rng.gen_range(0..pixel_width);
                    let h = zone_height * 15 / 100 + rng.gen_range(0..zone_height * 25 / 100 + 1);
                    // Trunk
                    if cx < pixel_width {
                        for row in 0..h {
                            heights[cx] = heights[cx].max(row + 1);
                        }
                    }
                    // Arms
                    let arm_h = h * 40 / 100 + rng.gen_range(0..h * 20 / 100 + 1);
                    let arm_len = 2 + rng.gen_range(0..3);
                    // Left arm
                    if rng.gen::<f64>() < 0.7 {
                        for dx in 1..=arm_len {
                            let ax = cx.saturating_sub(dx);
                            if ax < pixel_width {
                                heights[ax] = heights[ax].max(arm_h);
                            }
                        }
                        // Arm tip goes up
                        let tip_x = cx.saturating_sub(arm_len);
                        if tip_x < pixel_width {
                            heights[tip_x] = heights[tip_x].max(arm_h + rng.gen_range(1..4));
                        }
                    }
                    // Right arm
                    if rng.gen::<f64>() < 0.7 {
                        for dx in 1..=arm_len {
                            let ax = (cx + dx).min(pixel_width - 1);
                            if ax < pixel_width {
                                heights[ax] = heights[ax].max(arm_h);
                            }
                        }
                        let tip_x = (cx + arm_len).min(pixel_width - 1);
                        if tip_x < pixel_width {
                            heights[tip_x] = heights[tip_x].max(arm_h + rng.gen_range(1..4));
                        }
                    }
                }

                // Very few lights (campfires)
                if rng.gen::<f64>() < 0.3 {
                    let lx = rng.gen_range(0..pixel_width);
                    let py = base_y - 1;
                    if py < pixel_height {
                        lights.push(WindowLight {
                            px: lx,
                            py,
                            flicker_phase: rng.gen::<f64>() * TAU,
                        });
                    }
                }
            }
        }

        Skyline {
            heights,
            lights,
            skyline_type,
        }
    }

    /// Get the height at a given pixel x-coordinate (in pixels from bottom)
    fn height_at(&self, px: usize) -> usize {
        if px < self.heights.len() {
            self.heights[px]
        } else {
            0
        }
    }
}

// --- Explosion patterns ---

#[derive(Clone, Copy)]
enum ExplosionPattern {
    Sphere,
    Ring,
    DoubleRing,
    Willow,
}

impl ExplosionPattern {
    fn random(rng: &mut impl Rng) -> Self {
        match rng.gen_range(0..4) {
            0 => ExplosionPattern::Sphere,
            1 => ExplosionPattern::Ring,
            2 => ExplosionPattern::DoubleRing,
            _ => ExplosionPattern::Willow,
        }
    }
}

// --- Rocket ---

struct Rocket {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    hue: f64,
    trail: Vec<(f64, f64, f64)>, // (x, y, age)
    pattern: ExplosionPattern,
    age: f64,
}

// --- Particle ---

struct Particle {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    hue: f64,
    brightness: f64,
    age: f64,
    lifetime: f64,
    drag: f64,
    sparkle_phase: f64,
}

// --- Main scene ---

const MAX_PARTICLES: usize = 500;
const GRAVITY: f64 = 80.0;
const SKYLINE_CYCLE_TIME: f64 = 30.0;
const SILHOUETTE_COLOR: Color = Color::Rgb {
    r: 35,
    g: 40,
    b: 55,
};

/// Convert HSL (h: 0-1, s: 0-1, l: 0-1) to an RGB Color with brightness scaling.
fn hsl_color(h: f64, s: f64, l: f64, brightness: f64) -> Color {
    hsl_to_rgb(h, s, l, brightness)
}

/// Vivid firework color from a hue value with intensity fade.
fn firework_color(hue: f64, intensity: f64, brightness: f64) -> Color {
    hsl_color(hue, 0.95, 0.35 + intensity * 0.3, brightness)
}

pub struct FireworksScene {
    base: SceneBase,
    skyline: Skyline,
    skyline_idx: usize,
    skyline_timer: f64,
    rockets: Vec<Rocket>,
    particles: Vec<Particle>,
    next_launch: f64,
}

impl FireworksScene {
    pub fn new() -> Self {
        Self {
            base: SceneBase::new(),
            skyline: Skyline {
                heights: Vec::new(),
                lights: Vec::new(),
                skyline_type: SkylineType::City,
            },
            skyline_idx: 0,
            skyline_timer: 0.0,
            rockets: Vec::new(),
            particles: Vec::new(),
            next_launch: 0.5,
        }
    }

    fn launch_rocket(&mut self) {
        let mut rng = rand::thread_rng();
        let launch_x = rng.gen_range(
            (self.base.pixel_width as f64 * 0.1) as usize
                ..(self.base.pixel_width as f64 * 0.9) as usize + 1,
        );
        let launch_y = self.base.pixel_height - self.skyline.height_at(launch_x).max(1);

        self.rockets.push(Rocket {
            x: launch_x as f64,
            y: launch_y as f64,
            vx: rng.gen_range(-15.0..15.0),
            vy: -(120.0 + rng.gen::<f64>() * 60.0),
            hue: rng.gen::<f64>(),
            trail: Vec::with_capacity(20),
            pattern: ExplosionPattern::random(&mut rng),
            age: 0.0,
        });
    }

    fn explode_rocket(&mut self, rocket: &Rocket) {
        let mut rng = rand::thread_rng();

        match rocket.pattern {
            ExplosionPattern::Sphere => {
                let count = rng.gen_range(80..121);
                for _ in 0..count {
                    let angle = rng.gen::<f64>() * TAU;
                    let speed = 50.0 + rng.gen::<f64>() * 20.0;
                    self.spawn_particle(
                        rocket.x,
                        rocket.y,
                        angle.cos() * speed,
                        angle.sin() * speed,
                        rocket.hue + rng.gen_range(-0.05..0.05),
                        rng.gen_range(1.0..2.0),
                        rng.gen_range(0.95..0.98),
                    );
                }
            }
            ExplosionPattern::Ring => {
                let count = rng.gen_range(40..61);
                for _ in 0..count {
                    let angle = rng.gen::<f64>() * TAU;
                    let speed = 55.0 + rng.gen::<f64>() * 10.0;
                    self.spawn_particle(
                        rocket.x,
                        rocket.y,
                        angle.cos() * speed,
                        angle.sin() * speed * 0.3,
                        rocket.hue + rng.gen_range(-0.03..0.03),
                        rng.gen_range(1.2..2.2),
                        rng.gen_range(0.95..0.98),
                    );
                }
            }
            ExplosionPattern::DoubleRing => {
                // Inner ring - fast
                let count_inner = rng.gen_range(30..46);
                for _ in 0..count_inner {
                    let angle = rng.gen::<f64>() * TAU;
                    let speed = 60.0 + rng.gen::<f64>() * 15.0;
                    self.spawn_particle(
                        rocket.x,
                        rocket.y,
                        angle.cos() * speed,
                        angle.sin() * speed,
                        rocket.hue,
                        rng.gen_range(1.0..1.8),
                        rng.gen_range(0.95..0.98),
                    );
                }
                // Outer ring - slow, shifted hue
                let count_outer = rng.gen_range(30..46);
                let hue2 = (rocket.hue + 0.15).fract();
                for _ in 0..count_outer {
                    let angle = rng.gen::<f64>() * TAU;
                    let speed = 30.0 + rng.gen::<f64>() * 10.0;
                    self.spawn_particle(
                        rocket.x,
                        rocket.y,
                        angle.cos() * speed,
                        angle.sin() * speed,
                        hue2,
                        rng.gen_range(1.5..2.5),
                        rng.gen_range(0.96..0.99),
                    );
                }
            }
            ExplosionPattern::Willow => {
                let count = rng.gen_range(80..121);
                for _ in 0..count {
                    // Upward-biased cone
                    let angle = -PI / 2.0 + rng.gen_range(-PI / 4.0..PI / 4.0);
                    let speed = 40.0 + rng.gen::<f64>() * 30.0;
                    self.spawn_particle(
                        rocket.x,
                        rocket.y,
                        angle.cos() * speed + rng.gen_range(-10.0..10.0),
                        angle.sin() * speed,
                        rocket.hue + rng.gen_range(-0.05..0.05),
                        rng.gen_range(2.0..3.0),   // longer lifetime
                        rng.gen_range(0.92..0.96), // higher drag for droop
                    );
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn spawn_particle(
        &mut self,
        x: f64,
        y: f64,
        vx: f64,
        vy: f64,
        hue: f64,
        lifetime: f64,
        drag: f64,
    ) {
        // Cap particles
        if self.particles.len() >= MAX_PARTICLES {
            // Remove oldest
            self.particles.remove(0);
        }
        let mut rng = rand::thread_rng();
        self.particles.push(Particle {
            x,
            y,
            vx,
            vy,
            hue: hue.fract().abs(),
            brightness: 1.0,
            age: 0.0,
            lifetime,
            drag,
            sparkle_phase: rng.gen::<f64>() * TAU,
        });
    }
}

impl Scene for FireworksScene {
    fn name(&self) -> &str {
        "fireworks"
    }

    fn description(&self) -> &str {
        "Fireworks display over pixel-art skyline"
    }

    fn init(&mut self, width: usize, height: usize, mode: RenderMode) {
        self.base.init(width, height, mode);

        self.rockets.clear();
        self.particles.clear();
        self.skyline_idx = 0;
        self.skyline_timer = 0.0;
        self.next_launch = 0.5;
        self.skyline = Skyline::generate(
            self.base.pixel_width,
            self.base.pixel_height,
            SkylineType::City,
        );
    }

    fn update(&mut self, dt: f64, _palette: &Palette, _brightness: f64) {
        self.base.time += dt;
        self.skyline_timer += dt;

        // Cycle skyline
        if self.skyline_timer >= SKYLINE_CYCLE_TIME {
            self.skyline_timer = 0.0;
            self.skyline_idx = (self.skyline_idx + 1) % 3;
            let new_type = self.skyline.skyline_type.cycle();
            self.skyline =
                Skyline::generate(self.base.pixel_width, self.base.pixel_height, new_type);
        }

        // Launch rockets
        self.next_launch -= dt;
        if self.next_launch <= 0.0 {
            let mut rng = rand::thread_rng();
            self.launch_rocket();
            // 15% chance of simultaneous rockets
            if rng.gen::<f64>() < 0.15 {
                let extra = rng.gen_range(1..3);
                for _ in 0..extra {
                    self.launch_rocket();
                }
            }
            self.next_launch = rng.gen_range(0.5..2.0);
        }

        // Update rockets
        let mut exploding = Vec::new();
        for (i, rocket) in self.rockets.iter_mut().enumerate() {
            rocket.age += dt;
            rocket.vy += GRAVITY * dt;
            rocket.x += rocket.vx * dt;
            rocket.y += rocket.vy * dt;

            // Store trail
            rocket.trail.push((rocket.x, rocket.y, 0.0));
            if rocket.trail.len() > 18 {
                rocket.trail.remove(0);
            }
            // Age trail points
            for t in rocket.trail.iter_mut() {
                t.2 += dt;
            }

            // Explode at peak (vy >= 0 means falling)
            if rocket.vy >= 0.0 {
                exploding.push(i);
            }
        }

        // Process explosions (reverse order to keep indices valid)
        for &i in exploding.iter().rev() {
            let rocket = &self.rockets[i];
            self.explode_rocket(&Rocket {
                x: rocket.x,
                y: rocket.y,
                vx: rocket.vx,
                vy: rocket.vy,
                hue: rocket.hue,
                trail: Vec::new(),
                pattern: rocket.pattern,
                age: rocket.age,
            });
            self.rockets.remove(i);
        }

        // Update particles
        for p in self.particles.iter_mut() {
            p.age += dt;
            p.vy += GRAVITY * dt;
            p.vx *= p.drag;
            p.vy *= p.drag;
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            p.brightness = (1.0 - (p.age / p.lifetime).powf(0.7)).max(0.0);
            p.sparkle_phase += dt;
        }

        // Remove dead particles
        self.particles.retain(|p| p.age < p.lifetime);
    }

    fn render(&self, buffer: &mut FrameBuffer, palette: &Palette, brightness: f64) {
        let bg = palette.bg_color(brightness);

        match self.base.mode {
            RenderMode::Braille => {
                let mut canvas = BrailleCanvas::new(self.base.width, self.base.height);
                canvas.set_bg(bg);

                let pw = canvas.pixel_width;
                let ph = canvas.pixel_height;

                // Draw skyline silhouette
                for px in 0..pw.min(self.skyline.heights.len()) {
                    let h = self.skyline.height_at(px);
                    for dy in 0..h {
                        let py = ph.saturating_sub(1 + dy);
                        if py < ph {
                            canvas.set_pixel_colored(px, py, SILHOUETTE_COLOR);
                        }
                    }
                }

                // Draw window lights
                for light in &self.skyline.lights {
                    if light.px < pw && light.py < ph {
                        let flicker =
                            0.6 + 0.4 * (self.base.time * 3.0 + light.flicker_phase).sin().abs();
                        let fg = hsl_color(0.12, 0.6, 0.5, brightness * flicker);
                        canvas.set_pixel_colored(light.px, light.py, fg);
                    }
                }

                // Draw rocket trails
                for rocket in &self.rockets {
                    let trail_len = rocket.trail.len();
                    for (i, &(tx, ty, _age)) in rocket.trail.iter().enumerate() {
                        let fade = (i as f64 / trail_len.max(1) as f64) * 0.6 + 0.1;
                        let fg = firework_color(rocket.hue, fade, brightness);
                        let px = tx as usize;
                        let py = ty as usize;
                        if px < pw && py < ph {
                            canvas.set_pixel_colored(px, py, fg);
                        }
                    }

                    // Draw rocket head (bright)
                    let hx = rocket.x as usize;
                    let hy = rocket.y as usize;
                    if hx < pw && hy < ph {
                        let fg = firework_color(rocket.hue, 1.0, brightness);
                        canvas.set_pixel_colored(hx, hy, fg);
                        // Make head slightly larger
                        if hx + 1 < pw {
                            canvas.set_pixel_colored(hx + 1, hy, fg);
                        }
                        if hy > 0 {
                            canvas.set_pixel_colored(hx, hy - 1, fg);
                        }
                    }
                }

                // Draw particles
                for p in &self.particles {
                    let px = p.x as usize;
                    let py = p.y as usize;
                    if px < pw && py < ph && p.brightness > 0.01 {
                        let sparkle = 1.0 + 0.3 * (p.sparkle_phase * 20.0).sin();
                        let intensity = (p.brightness * sparkle).clamp(0.0, 1.0);
                        let fg = firework_color(p.hue, intensity, brightness);
                        canvas.set_pixel_colored(px, py, fg);
                    }
                }

                canvas.blit(buffer);
            }
            _ => {
                // Block / ASCII fallback at terminal resolution
                buffer.clear_back_with_bg(bg);

                let tw = self.base.width;
                let th = self.base.height;

                // Draw skyline
                for x in 0..tw.min(self.skyline.heights.len()) {
                    let h_pixels = self.skyline.height_at(x);
                    // In non-braille mode, pixel coords == terminal coords
                    let h_cells = h_pixels;
                    for dy in 0..h_cells {
                        let y = th.saturating_sub(1 + dy);
                        if y < th {
                            buffer.set(
                                x,
                                y,
                                Cell {
                                    ch: '\u{2588}',
                                    fg: SILHOUETTE_COLOR,
                                    bg,
                                },
                            );
                        }
                    }
                }

                // Draw window lights
                for light in &self.skyline.lights {
                    if light.px < tw && light.py < th {
                        let flicker =
                            0.6 + 0.4 * (self.base.time * 3.0 + light.flicker_phase).sin().abs();
                        let fg = hsl_color(0.12, 0.6, 0.5, brightness * flicker);
                        buffer.set(
                            light.px,
                            light.py,
                            Cell {
                                ch: '\u{2588}',
                                fg,
                                bg,
                            },
                        );
                    }
                }

                // Draw rockets
                for rocket in &self.rockets {
                    let rx = rocket.x as usize;
                    let ry = rocket.y as usize;
                    if rx < tw && ry < th {
                        let fg = firework_color(rocket.hue, 1.0, brightness);
                        buffer.set(
                            rx,
                            ry,
                            Cell {
                                ch: '\u{2588}',
                                fg,
                                bg,
                            },
                        );
                    }
                    // Trail
                    for (i, &(tx, ty, _)) in rocket.trail.iter().enumerate() {
                        let fade = (i as f64 / rocket.trail.len().max(1) as f64) * 0.5;
                        let fg = firework_color(rocket.hue, fade, brightness);
                        let px = tx as usize;
                        let py = ty as usize;
                        if px < tw && py < th {
                            buffer.set(
                                px,
                                py,
                                Cell {
                                    ch: '\u{2592}',
                                    fg,
                                    bg,
                                },
                            );
                        }
                    }
                }

                // Draw particles
                for p in &self.particles {
                    let px = p.x as usize;
                    let py = p.y as usize;
                    if px < tw && py < th && p.brightness > 0.01 {
                        let sparkle = 1.0 + 0.3 * (p.sparkle_phase * 20.0).sin();
                        let intensity = (p.brightness * sparkle).clamp(0.0, 1.0);
                        let fg = firework_color(p.hue, intensity, brightness);
                        let ch = if intensity > 0.7 {
                            '\u{2588}'
                        } else if intensity > 0.4 {
                            '\u{2593}'
                        } else if intensity > 0.2 {
                            '\u{2592}'
                        } else {
                            '\u{2591}'
                        };
                        buffer.set(px, py, Cell { ch, fg, bg });
                    }
                }
            }
        }
    }

    fn resize(&mut self, width: usize, height: usize) {
        self.init(width, height, self.base.mode);
    }
}

inventory::submit! {
    crate::scene::SceneEntry { factory: || Box::new(FireworksScene::new()) }
}
