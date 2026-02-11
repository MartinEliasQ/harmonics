pub mod attractor;
pub mod base;
pub mod boids;
pub mod casita;
pub mod fireworks;
pub mod fractal;
pub mod lissajous;
pub mod lsystem;
pub mod perlin;
pub mod physarum;
pub mod reaction_diffusion;
pub mod sandpile;
pub mod sauron;
pub mod smoothlife;
pub mod supernova;
pub mod voronoi;
pub mod waves;

use crate::color::palettes::Palette;
use crate::renderer::buffer::FrameBuffer;

#[derive(Clone, Copy, PartialEq)]
#[allow(dead_code)]
pub enum RenderMode {
    Braille,
    Block,
    Ascii,
}

pub trait Scene {
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    fn init(&mut self, width: usize, height: usize, mode: RenderMode);
    fn update(&mut self, dt: f64, palette: &Palette, brightness: f64);
    fn render(&self, buffer: &mut FrameBuffer, palette: &Palette, brightness: f64);
    fn resize(&mut self, width: usize, height: usize);
}

// --- Auto-registration via inventory ---

pub struct SceneEntry {
    pub factory: fn() -> Box<dyn Scene>,
}

inventory::collect!(SceneEntry);

/// Instantiate all registered scenes, sorted by name.
pub fn create_all_scenes() -> Vec<Box<dyn Scene>> {
    let mut scenes: Vec<Box<dyn Scene>> = inventory::iter::<SceneEntry>()
        .map(|entry| (entry.factory)())
        .collect();
    scenes.sort_by(|a, b| a.name().cmp(b.name()));
    scenes
}

// --- Scene manager ---

#[derive(Clone, Copy, PartialEq)]
pub enum TransitionType {
    Crossfade,
    Dissolve,
    None,
}

impl TransitionType {
    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "dissolve" => Self::Dissolve,
            "none" => Self::None,
            _ => Self::Crossfade,
        }
    }
}

pub struct SceneManager {
    scenes: Vec<Box<dyn Scene>>,
    current_idx: usize,
    scene_time: f64,
    scene_duration: f64,
    transition_type: TransitionType,
    transitioning: bool,
    transition_progress: f64,
    transition_duration: f64,
    prev_buffer: Option<FrameBuffer>,
    render_mode: RenderMode,
    speed_mult: f64,
    brightness_offset: f64,
    palette_idx: usize,
    width: usize,
    height: usize,
}

impl SceneManager {
    pub fn new(
        width: usize,
        height: usize,
        scene_filter: Option<&str>,
        random: bool,
        duration: u64,
        transition: &str,
        mode: RenderMode,
    ) -> Self {
        let mut scenes = create_all_scenes();

        // If a specific scene is requested, filter to just that one
        let start_idx = if let Some(filter) = scene_filter {
            scenes.iter().position(|s| s.name() == filter).unwrap_or(0)
        } else {
            0
        };

        // If random order requested and no specific scene, shuffle
        if random && scene_filter.is_none() {
            use rand::seq::SliceRandom;
            let mut rng = rand::thread_rng();
            scenes.shuffle(&mut rng);
        }

        let mut mgr = Self {
            scenes,
            current_idx: start_idx,
            scene_time: 0.0,
            scene_duration: duration as f64,
            transition_type: TransitionType::from_str(transition),
            transitioning: false,
            transition_progress: 0.0,
            transition_duration: 3.0,
            prev_buffer: None,
            render_mode: mode,
            speed_mult: 1.0,
            brightness_offset: 0.0,
            palette_idx: 0,
            width,
            height,
        };

        if !mgr.scenes.is_empty() {
            mgr.scenes[mgr.current_idx].init(width, height, mode);
        }

        mgr
    }

    pub fn update(&mut self, dt: f64, palette: &Palette, brightness: f64) {
        let effective_brightness = (brightness + self.brightness_offset).clamp(0.1, 1.0);

        if self.scenes.is_empty() {
            return;
        }

        let dt = dt * self.speed_mult;
        self.scene_time += dt;

        // Check if we need to start a transition
        if !self.transitioning && self.scene_time >= self.scene_duration && self.scenes.len() > 1 {
            self.start_transition();
        }

        // Update transition
        if self.transitioning {
            self.transition_progress += dt / self.transition_duration;
            if self.transition_progress >= 1.0 {
                self.transitioning = false;
                self.transition_progress = 0.0;
                self.prev_buffer = None;
            }
        }

        self.scenes[self.current_idx].update(dt, palette, effective_brightness);
    }

    pub fn render(&mut self, buffer: &mut FrameBuffer, palette: &Palette, brightness: f64) {
        let effective_brightness = (brightness + self.brightness_offset).clamp(0.1, 1.0);

        if self.scenes.is_empty() {
            return;
        }

        self.scenes[self.current_idx].render(buffer, palette, effective_brightness);

        // Apply transition effect
        if self.transitioning {
            if let Some(ref prev) = self.prev_buffer {
                match self.transition_type {
                    TransitionType::Crossfade => {
                        self.apply_crossfade(buffer, prev);
                    }
                    TransitionType::Dissolve => {
                        self.apply_dissolve(buffer, prev);
                    }
                    TransitionType::None => {}
                }
            }
        }
    }

    fn start_transition(&mut self) {
        if self.transition_type == TransitionType::None {
            self.advance_scene();
            return;
        }

        self.prev_buffer = Some(FrameBuffer::new(self.width, self.height));

        self.transitioning = true;
        self.transition_progress = 0.0;
        self.advance_scene();
    }

    fn advance_scene(&mut self) {
        if self.scenes.len() <= 1 {
            self.scene_time = 0.0;
            return;
        }
        self.current_idx = (self.current_idx + 1) % self.scenes.len();
        self.scenes[self.current_idx].init(self.width, self.height, self.render_mode);
        self.scene_time = 0.0;
    }

    fn apply_crossfade(&self, buffer: &mut FrameBuffer, _prev: &FrameBuffer) {
        let alpha = self.transition_progress;
        for y in 0..buffer.height {
            for x in 0..buffer.width {
                let cell = buffer.get_back(x, y);
                if let crossterm::style::Color::Rgb { r, g, b } = cell.fg {
                    let r = (r as f64 * alpha) as u8;
                    let g = (g as f64 * alpha) as u8;
                    let b = (b as f64 * alpha) as u8;
                    let mut new_cell = cell;
                    new_cell.fg = crossterm::style::Color::Rgb { r, g, b };
                    buffer.set(x, y, new_cell);
                }
            }
        }
    }

    fn apply_dissolve(&self, buffer: &mut FrameBuffer, _prev: &FrameBuffer) {
        use rand::Rng;
        let mut rng = rand::thread_rng();
        let threshold = self.transition_progress;
        for y in 0..buffer.height {
            for x in 0..buffer.width {
                if rng.gen::<f64>() > threshold {
                    buffer.set(x, y, crate::renderer::buffer::Cell::default());
                }
            }
        }
    }

    pub fn next_scene(&mut self, width: usize, height: usize) {
        self.width = width;
        self.height = height;
        self.transitioning = false;
        self.prev_buffer = None;
        self.advance_scene();
    }

    pub fn cycle_palette(&mut self) {
        self.palette_idx = (self.palette_idx + 1) % 5;
    }

    pub fn adjust_speed(&mut self, delta: f64) {
        self.speed_mult = (self.speed_mult + delta).clamp(0.1, 3.0);
    }

    pub fn adjust_brightness(&mut self, delta: f64) {
        self.brightness_offset = (self.brightness_offset + delta).clamp(-0.5, 0.5);
    }

    pub fn resize(&mut self, width: usize, height: usize) {
        self.width = width;
        self.height = height;
        if !self.scenes.is_empty() {
            self.scenes[self.current_idx].resize(width, height);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn all_scenes_have_unique_names() {
        let scenes = create_all_scenes();
        let mut names = HashSet::new();
        for scene in &scenes {
            assert!(
                names.insert(scene.name().to_string()),
                "Duplicate scene name: {}",
                scene.name()
            );
        }
        assert!(
            scenes.len() >= 16,
            "Expected at least 16 scenes, got {}",
            scenes.len()
        );
    }

    #[test]
    fn all_scenes_have_descriptions() {
        let scenes = create_all_scenes();
        for scene in &scenes {
            assert!(
                !scene.description().is_empty(),
                "Scene '{}' has empty description",
                scene.name()
            );
        }
    }

    #[test]
    fn all_scenes_init_without_panic() {
        let modes = [RenderMode::Braille, RenderMode::Block, RenderMode::Ascii];
        for mode in &modes {
            let mut scenes = create_all_scenes();
            for scene in &mut scenes {
                scene.init(80, 24, *mode);
            }
        }
    }

    #[test]
    fn all_scenes_render_without_panic() {
        let palette = Palette::from_name("sage");
        let modes = [RenderMode::Braille, RenderMode::Block, RenderMode::Ascii];
        for mode in &modes {
            let mut scenes = create_all_scenes();
            for scene in &mut scenes {
                scene.init(80, 24, *mode);
                scene.update(0.016, &palette, 0.8);
                let mut buffer = FrameBuffer::new(80, 24);
                scene.render(&mut buffer, &palette, 0.8);
            }
        }
    }
}
