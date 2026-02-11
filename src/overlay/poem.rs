use crossterm::style::Color;
use rand::Rng;
use serde::Deserialize;
use std::collections::HashMap;

use crate::renderer::buffer::{Cell, FrameBuffer};

#[derive(Deserialize)]
struct PoemData {
    stanzas: Vec<Vec<String>>,
    pools: HashMap<String, Vec<String>>,
}

enum PoemState {
    FadeIn,
    Holding,
    FadeOut,
    Paused,
}

pub struct PoemOverlay {
    data: PoemData,
    current_lines: Vec<String>,
    state: PoemState,
    state_time: f64,
    hold_duration: f64,
    pause_duration: f64,
    fade_duration: f64,
    stagger_delay: f64,
    last_stanza_index: Option<usize>,
}

impl PoemOverlay {
    pub fn new() -> Self {
        let json_str = include_str!("poems.json");
        let data: PoemData = serde_json::from_str(json_str).expect("Invalid poems.json");
        Self::from_data(data)
    }

    pub fn from_file(path: &str) -> Self {
        let json_str = std::fs::read_to_string(path)
            .unwrap_or_else(|e| panic!("Cannot read poem file '{}': {}", path, e));
        let data: PoemData = serde_json::from_str(&json_str)
            .unwrap_or_else(|e| panic!("Invalid poem JSON in '{}': {}", path, e));
        Self::from_data(data)
    }

    fn from_data(data: PoemData) -> Self {
        let mut overlay = Self {
            data,
            current_lines: Vec::new(),
            state: PoemState::Paused,
            state_time: 0.0,
            hold_duration: 25.0,
            pause_duration: 1.0,
            fade_duration: 2.0,
            stagger_delay: 0.6,
            last_stanza_index: None,
        };
        overlay.pick_poem();
        overlay
    }

    fn pick_poem(&mut self) {
        let mut rng = rand::thread_rng();
        let use_curated = rng.gen_bool(0.5) && !self.data.stanzas.is_empty();

        if use_curated {
            let mut idx = rng.gen_range(0..self.data.stanzas.len());
            if self.data.stanzas.len() > 1 {
                if let Some(last) = self.last_stanza_index {
                    while idx == last {
                        idx = rng.gen_range(0..self.data.stanzas.len());
                    }
                }
            }
            self.last_stanza_index = Some(idx);
            self.current_lines = self.data.stanzas[idx].clone();
        } else {
            let mut lines = Vec::new();
            if let Some(pool) = self.data.pools.get("openings") {
                if !pool.is_empty() {
                    lines.push(pool[rng.gen_range(0..pool.len())].clone());
                }
            }
            if let Some(pool) = self.data.pools.get("middles") {
                if !pool.is_empty() {
                    lines.push(pool[rng.gen_range(0..pool.len())].clone());
                }
            }
            if let Some(pool) = self.data.pools.get("closings") {
                if !pool.is_empty() {
                    lines.push(pool[rng.gen_range(0..pool.len())].clone());
                }
            }
            self.last_stanza_index = None;
            self.current_lines = lines;
        }

        if self.current_lines.is_empty() {
            self.current_lines = vec!["el silencio también es música".to_string()];
        }
    }

    fn line_alpha(&self, line_index: usize) -> f64 {
        match self.state {
            PoemState::FadeIn => {
                let line_start = line_index as f64 * self.stagger_delay;
                let elapsed = self.state_time - line_start;
                if elapsed <= 0.0 {
                    0.0
                } else {
                    (elapsed / self.fade_duration).min(1.0)
                }
            }
            PoemState::Holding => 1.0,
            PoemState::FadeOut => (1.0 - self.state_time / self.fade_duration).max(0.0),
            PoemState::Paused => 0.0,
        }
    }

    fn total_fade_in_duration(&self) -> f64 {
        let n = self.current_lines.len().saturating_sub(1);
        self.fade_duration + n as f64 * self.stagger_delay
    }

    pub fn update(&mut self, dt: f64) {
        self.state_time += dt;

        match self.state {
            PoemState::FadeIn => {
                if self.state_time >= self.total_fade_in_duration() {
                    self.state = PoemState::Holding;
                    self.state_time = 0.0;
                    let mut rng = rand::thread_rng();
                    self.hold_duration = rng.gen_range(20.0..30.0);
                }
            }
            PoemState::Holding => {
                if self.state_time >= self.hold_duration {
                    self.state = PoemState::FadeOut;
                    self.state_time = 0.0;
                }
            }
            PoemState::FadeOut => {
                if self.state_time >= self.fade_duration {
                    self.state = PoemState::Paused;
                    self.state_time = 0.0;
                    let mut rng = rand::thread_rng();
                    self.pause_duration = rng.gen_range(3.0..5.0);
                }
            }
            PoemState::Paused => {
                if self.state_time >= self.pause_duration {
                    self.pick_poem();
                    self.state = PoemState::FadeIn;
                    self.state_time = 0.0;
                }
            }
        }
    }

    pub fn render(&self, buffer: &mut FrameBuffer) {
        if buffer.height < 10 || buffer.width < 20 {
            return;
        }

        let max_line_width = buffer.width.saturating_sub(4);
        let num_lines = self.current_lines.len();
        let total_height = if num_lines > 0 {
            (num_lines - 1) * 2 + 1
        } else {
            return;
        };
        let start_y = ((buffer.height * 2) / 3).min(buffer.height.saturating_sub(total_height + 2));

        let base_r = 255.0_f64;
        let base_g = 245.0_f64;
        let base_b = 0.0_f64;

        for (i, line) in self.current_lines.iter().enumerate() {
            let y = start_y + i * 2;
            if y >= buffer.height {
                break;
            }

            let alpha = self.line_alpha(i);
            if alpha <= 0.0 {
                continue;
            }

            let display_line: String = if line.chars().count() > max_line_width {
                line.chars().take(max_line_width).collect()
            } else {
                line.clone()
            };

            let fg = Color::Rgb {
                r: (base_r * alpha) as u8,
                g: (base_g * alpha) as u8,
                b: (base_b * alpha) as u8,
            };

            let char_count = display_line.chars().count();
            let x_start = buffer.width.saturating_sub(char_count) / 2;

            for (j, ch) in display_line.chars().enumerate() {
                let x = x_start + j;
                if x < buffer.width {
                    let existing = buffer.get_back(x, y);
                    buffer.set(
                        x,
                        y,
                        Cell {
                            ch,
                            fg,
                            bg: existing.bg,
                        },
                    );
                }
            }
        }
    }
}
