use crate::color::palettes::Palette;
use crate::math::lsystem_grammar::{interpret_lsystem, LSystem, Segment};
use crate::renderer::braille::BrailleCanvas;
use crate::renderer::buffer::{Cell, FrameBuffer};
use crate::scene::base::SceneBase;
use crate::scene::{RenderMode, Scene};
use rand::Rng;

enum TreePhase {
    Growing,
    Holding,
    FadingOut,
}

struct TreePreset {
    lsystem: LSystem,
    iterations: usize,
    angle_delta: f64,
}

pub struct LSystemScene {
    segments: Vec<Segment>,
    max_depth: usize,
    growth_progress: f64,
    phase: TreePhase,
    phase_time: f64,
    grow_duration: f64,
    hold_duration: f64,
    fade_duration: f64,
    fade_alpha: f64,
    preset_idx: usize,
    presets: Vec<TreePreset>,
    base: SceneBase,
}

impl LSystemScene {
    pub fn new() -> Self {
        let presets = vec![
            TreePreset {
                lsystem: LSystem::bush(),
                iterations: 4,
                angle_delta: 22.5_f64.to_radians(),
            },
            TreePreset {
                lsystem: LSystem::stochastic_tree(),
                iterations: 5,
                angle_delta: 25.0_f64.to_radians(),
            },
            TreePreset {
                lsystem: LSystem::fern(),
                iterations: 5,
                angle_delta: 25.0_f64.to_radians(),
            },
            TreePreset {
                lsystem: LSystem::binary_tree(),
                iterations: 6,
                angle_delta: 45.0_f64.to_radians(),
            },
        ];

        Self {
            segments: Vec::new(),
            max_depth: 0,
            growth_progress: 0.0,
            phase: TreePhase::Growing,
            phase_time: 0.0,
            grow_duration: 15.0,
            hold_duration: 5.0,
            fade_duration: 3.0,
            fade_alpha: 1.0,
            preset_idx: 0,
            presets,
            base: SceneBase::new(),
        }
    }

    fn generate_tree(&mut self) {
        let preset = &self.presets[self.preset_idx];
        let mut rng = rand::thread_rng();
        let instructions = preset.lsystem.generate(preset.iterations, &mut rng);

        let pixel_w = self.base.pixel_width as f64;
        let pixel_h = self.base.pixel_height as f64;

        let step_length = pixel_h.min(pixel_w) / (preset.iterations as f64 * 8.0);
        let start_x = pixel_w / 2.0;
        let start_y = pixel_h * 0.9;
        let start_angle = -std::f64::consts::FRAC_PI_2;

        self.segments = interpret_lsystem(
            &instructions,
            start_x,
            start_y,
            start_angle,
            step_length,
            preset.angle_delta,
        );

        self.max_depth = self.segments.iter().map(|s| s.depth).max().unwrap_or(0);
    }
}

impl Scene for LSystemScene {
    fn init(&mut self, width: usize, height: usize, mode: RenderMode) {
        self.base.init(width, height, mode);
        self.growth_progress = 0.0;
        self.phase = TreePhase::Growing;
        self.phase_time = 0.0;
        self.fade_alpha = 1.0;
        self.preset_idx = rand::thread_rng().gen_range(0..self.presets.len());
        self.generate_tree();
    }

    fn update(&mut self, dt: f64, _palette: &Palette, _brightness: f64) {
        self.base.time += dt;
        self.phase_time += dt;

        match self.phase {
            TreePhase::Growing => {
                self.growth_progress = (self.phase_time / self.grow_duration).min(1.0);
                if self.growth_progress >= 1.0 {
                    self.phase = TreePhase::Holding;
                    self.phase_time = 0.0;
                }
            }
            TreePhase::Holding => {
                if self.phase_time >= self.hold_duration {
                    self.phase = TreePhase::FadingOut;
                    self.phase_time = 0.0;
                }
            }
            TreePhase::FadingOut => {
                self.fade_alpha = 1.0 - (self.phase_time / self.fade_duration).min(1.0);
                if self.fade_alpha <= 0.0 {
                    self.preset_idx = (self.preset_idx + 1) % self.presets.len();
                    self.generate_tree();
                    self.growth_progress = 0.0;
                    self.phase = TreePhase::Growing;
                    self.phase_time = 0.0;
                    self.fade_alpha = 1.0;
                }
            }
        }
    }

    fn render(&self, buffer: &mut FrameBuffer, palette: &Palette, brightness: f64) {
        let bg = palette.bg_color(brightness);
        let effective_brightness = brightness * self.fade_alpha;

        if self.segments.is_empty() {
            buffer.clear_back_with_bg(bg);
            return;
        }

        let num_visible = ((self.segments.len() as f64 * self.growth_progress) as usize).max(1);
        let pixel_h = self.base.pixel_height as f64;

        match self.base.mode {
            RenderMode::Braille => {
                let mut canvas = BrailleCanvas::new(self.base.width, self.base.height);
                canvas.set_bg(bg);

                for seg in self.segments.iter().take(num_visible) {
                    let depth_t = if self.max_depth > 0 {
                        seg.depth as f64 / self.max_depth as f64
                    } else {
                        0.0
                    };
                    let t = depth_t * 0.8 + 0.1;

                    let wind_strength = (1.0 - seg.y0 / pixel_h).max(0.0) * 3.0;
                    let wind = (self.base.time * 0.5 + seg.y0 * 0.02).sin() * wind_strength;

                    let x0 = seg.x0 + wind;
                    let y0 = seg.y0;
                    let x1 = seg.x1 + wind;
                    let y1 = seg.y1;

                    let fg = palette.sample(t, effective_brightness);
                    canvas.draw_line(x0, y0, x1, y1, fg);
                }

                canvas.blit(buffer);
            }
            _ => {
                buffer.clear_back_with_bg(bg);

                for seg in self.segments.iter().take(num_visible) {
                    let depth_t = if self.max_depth > 0 {
                        seg.depth as f64 / self.max_depth as f64
                    } else {
                        0.0
                    };
                    let t = depth_t * 0.8 + 0.1;
                    let fg = palette.sample(t, effective_brightness);

                    let wind_strength = (1.0 - seg.y1 / pixel_h).max(0.0) * 3.0;
                    let wind = (self.base.time * 0.5 + seg.y1 * 0.02).sin() * wind_strength;

                    let x = (seg.x1 + wind) as usize;
                    let y = seg.y1 as usize;
                    if x < self.base.width && y < self.base.height {
                        let ch = if seg.depth == 0 {
                            '\u{2502}' // box vertical
                        } else if seg.depth <= 2 {
                            '\u{2571}' // box diagonal
                        } else {
                            '\u{00B7}' // middle dot
                        };
                        buffer.set(x, y, Cell { ch, fg, bg });
                    }
                }
            }
        }
    }

    fn resize(&mut self, width: usize, height: usize) {
        self.base.width = width;
        self.base.height = height;
        self.generate_tree();
    }

    fn name(&self) -> &str {
        "lsystem"
    }

    fn description(&self) -> &str {
        "L-system fractal tree growth"
    }
}

inventory::submit! {
    crate::scene::SceneEntry { factory: || Box::new(LSystemScene::new()) }
}
