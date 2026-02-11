use crate::color::palettes::Palette;
use crate::renderer::ascii::AsciiCanvas;
use crate::renderer::block::BlockCanvas;
use crate::renderer::braille::BrailleCanvas;
use crate::renderer::buffer::FrameBuffer;
use crate::scene::base::SceneBase;
use crate::scene::{RenderMode, Scene};
use noise::{NoiseFn, Perlin};
use rand::Rng;

struct Particle {
    x: f64,
    y: f64,
    age: u32,
    max_age: u32,
    speed: f64,
}

pub struct PerlinScene {
    particles: Vec<Particle>,
    /// Persistent braille canvas for trail accumulation
    trail_canvas: BrailleCanvas,
    perlin: Perlin,
    base: SceneBase,
    frame_count: u64,
    noise_scale: f64,
}

impl PerlinScene {
    pub fn new() -> Self {
        Self {
            particles: Vec::new(),
            trail_canvas: BrailleCanvas::new(1, 1),
            perlin: Perlin::new(42),
            base: SceneBase::new(),
            frame_count: 0,
            noise_scale: 0.008,
        }
    }

    fn spawn_particle(rng: &mut impl Rng, pixel_w: f64, pixel_h: f64) -> Particle {
        Particle {
            x: rng.gen::<f64>() * pixel_w,
            y: rng.gen::<f64>() * pixel_h,
            age: 0,
            max_age: rng.gen_range(50..200),
            speed: 1.2 + rng.gen::<f64>() * 0.6,
        }
    }

    fn particle_count(width: usize, height: usize) -> usize {
        ((width * height) / 4).clamp(500, 2000)
    }

    fn noise_at(&self, x: f64, y: f64) -> f64 {
        self.perlin.get([
            x * self.noise_scale,
            y * self.noise_scale,
            self.base.time * 0.08,
        ])
    }
}

impl Scene for PerlinScene {
    fn init(&mut self, width: usize, height: usize, mode: RenderMode) {
        self.base.init(width, height, mode);
        self.frame_count = 0;
        self.trail_canvas = BrailleCanvas::new(width, height);

        let mut rng = rand::thread_rng();
        self.perlin = Perlin::new(rng.gen::<u32>());

        let pixel_w = self.trail_canvas.pixel_width as f64;
        let pixel_h = self.trail_canvas.pixel_height as f64;
        let num_particles = Self::particle_count(width, height);

        self.particles.clear();
        for _ in 0..num_particles {
            self.particles
                .push(Self::spawn_particle(&mut rng, pixel_w, pixel_h));
        }
    }

    fn update(&mut self, dt: f64, palette: &Palette, brightness: f64) {
        self.base.time += dt;
        self.frame_count += 1;

        // Determine bounds based on render mode
        let (bound_w, bound_h) = match self.base.mode {
            RenderMode::Braille => (
                self.trail_canvas.pixel_width as f64,
                self.trail_canvas.pixel_height as f64,
            ),
            RenderMode::Block | RenderMode::Ascii => {
                (self.base.width as f64, self.base.height as f64)
            }
        };

        let mut rng = rand::thread_rng();

        // Periodically clear the trail canvas for a fade effect
        if self.frame_count.is_multiple_of(30) {
            self.trail_canvas.clear();
        }

        // Extract noise fields to avoid borrow conflict with self.particles
        let perlin = &self.perlin;
        let noise_scale = self.noise_scale;
        let time = self.base.time;
        let mode = self.base.mode;

        for particle in &mut self.particles {
            particle.age += 1;

            // Respawn if too old or out of bounds
            if particle.age > particle.max_age
                || particle.x < 0.0
                || particle.x >= bound_w
                || particle.y < 0.0
                || particle.y >= bound_h
            {
                *particle = Self::spawn_particle(&mut rng, bound_w, bound_h);
                continue;
            }

            // Sample noise at particle position to get flow angle
            let noise_val = perlin.get([
                particle.x * noise_scale,
                particle.y * noise_scale,
                time * 0.08,
            ]);
            let angle = noise_val * std::f64::consts::TAU * 2.0;

            // Move particle along the flow field
            particle.x += angle.cos() * particle.speed;
            particle.y += angle.sin() * particle.speed;

            // Accumulate trails into the persistent braille canvas (braille mode only)
            if mode == RenderMode::Braille
                && particle.x >= 0.0
                && particle.x < bound_w
                && particle.y >= 0.0
                && particle.y < bound_h
            {
                let nv = perlin.get([
                    particle.x * noise_scale,
                    particle.y * noise_scale,
                    time * 0.08,
                ]);
                let t = (nv * 0.5 + 0.5).clamp(0.0, 1.0);
                let age_fade = 1.0 - (particle.age as f64 / particle.max_age as f64);
                let fg = palette.sample(t, brightness * age_fade.clamp(0.3, 1.0));
                self.trail_canvas
                    .set_pixel_colored(particle.x as usize, particle.y as usize, fg);
            }
        }
    }

    fn render(&self, buffer: &mut FrameBuffer, palette: &Palette, brightness: f64) {
        match self.base.mode {
            RenderMode::Braille => {
                // First blit accumulated trails (provides the persistent trail effect)
                self.trail_canvas.blit(buffer);

                // Then overlay current live particle positions on top
                let mut canvas = BrailleCanvas::new(self.base.width, self.base.height);
                let bg = palette.bg_color(brightness);
                canvas.set_bg(bg);

                let pixel_w = canvas.pixel_width as f64;
                let pixel_h = canvas.pixel_height as f64;

                for particle in &self.particles {
                    if particle.x >= 0.0
                        && particle.x < pixel_w
                        && particle.y >= 0.0
                        && particle.y < pixel_h
                    {
                        let t = (self.noise_at(particle.x, particle.y) * 0.5 + 0.5).clamp(0.0, 1.0);
                        let age_fade = 1.0 - (particle.age as f64 / particle.max_age as f64);
                        let fg = palette.sample(t, brightness * age_fade.clamp(0.3, 1.0));
                        canvas.set_pixel_colored(particle.x as usize, particle.y as usize, fg);
                    }
                }

                canvas.blit(buffer);
            }

            RenderMode::Block => {
                let mut canvas = BlockCanvas::new(self.base.width, self.base.height);
                let bg = palette.bg_color(brightness);
                canvas.set_bg(bg);

                for particle in &self.particles {
                    let cx = particle.x as usize;
                    let cy = particle.y as usize;
                    if cx < self.base.width && cy < self.base.height {
                        let t = (self.noise_at(particle.x, particle.y) * 0.5 + 0.5).clamp(0.0, 1.0);
                        let age_fade = 1.0 - (particle.age as f64 / particle.max_age as f64);
                        let intensity = age_fade.clamp(0.2, 1.0);
                        let fg = palette.sample(t, brightness * age_fade.clamp(0.3, 1.0));
                        canvas.set(cx, cy, intensity, fg);
                    }
                }

                canvas.blit(buffer);
            }

            RenderMode::Ascii => {
                let mut canvas = AsciiCanvas::new(self.base.width, self.base.height);
                let bg = palette.bg_color(brightness);
                canvas.set_bg(bg);

                for particle in &self.particles {
                    let cx = particle.x as usize;
                    let cy = particle.y as usize;
                    if cx < self.base.width && cy < self.base.height {
                        let t = (self.noise_at(particle.x, particle.y) * 0.5 + 0.5).clamp(0.0, 1.0);
                        let age_fade = 1.0 - (particle.age as f64 / particle.max_age as f64);
                        let intensity = age_fade.clamp(0.2, 1.0);
                        let fg = palette.sample(t, brightness * age_fade.clamp(0.3, 1.0));
                        canvas.set(cx, cy, intensity, fg);
                    }
                }

                canvas.blit(buffer);
            }
        }
    }

    fn resize(&mut self, width: usize, height: usize) {
        self.base.width = width;
        self.base.height = height;
        self.trail_canvas.resize(width, height);

        let mut rng = rand::thread_rng();
        let (bound_w, bound_h) = match self.base.mode {
            RenderMode::Braille => (
                self.trail_canvas.pixel_width as f64,
                self.trail_canvas.pixel_height as f64,
            ),
            RenderMode::Block | RenderMode::Ascii => (width as f64, height as f64),
        };

        let num_particles = Self::particle_count(width, height);
        self.particles.clear();
        for _ in 0..num_particles {
            self.particles
                .push(Self::spawn_particle(&mut rng, bound_w, bound_h));
        }
    }

    fn name(&self) -> &str {
        "perlin"
    }

    fn description(&self) -> &str {
        "Perlin noise flow fields with drifting particles"
    }
}

inventory::submit! {
    crate::scene::SceneEntry { factory: || Box::new(PerlinScene::new()) }
}
