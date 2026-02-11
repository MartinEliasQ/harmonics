use crate::renderer::buffer::{Cell, FrameBuffer};
use crossterm::style::Color;

/// Breathing exercise phases using the 4-7-8 technique
#[derive(Debug, Clone, Copy, PartialEq)]
enum BreathPhase {
    Inhale,
    Hold,
    Exhale,
}

/// A guided breathing exercise overlay that renders on top of any scene
pub struct BreathingOverlay {
    active: bool,
    phase: BreathPhase,
    phase_time: f64,
    total_cycles: u32,

    // Timing constants (in seconds)
    inhale_duration: f64,
    hold_duration: f64,
    exhale_duration: f64,

    // Visual properties
    min_radius: f64,
    max_radius: f64,
}

impl BreathingOverlay {
    /// Create a new breathing overlay (starts inactive)
    pub fn new() -> Self {
        Self {
            active: false,
            phase: BreathPhase::Inhale,
            phase_time: 0.0,
            total_cycles: 0,

            // 4-7-8 breathing technique
            inhale_duration: 4.0,
            hold_duration: 7.0,
            exhale_duration: 8.0,

            // Circle radius range (in terminal character units)
            min_radius: 2.0,
            max_radius: 6.0,
        }
    }

    /// Update the breathing state
    pub fn update(&mut self, dt: f64) {
        if !self.active {
            return;
        }

        self.phase_time += dt;

        // Transition to next phase when duration elapsed
        match self.phase {
            BreathPhase::Inhale => {
                if self.phase_time >= self.inhale_duration {
                    self.phase = BreathPhase::Hold;
                    self.phase_time = 0.0;
                }
            }
            BreathPhase::Hold => {
                if self.phase_time >= self.hold_duration {
                    self.phase = BreathPhase::Exhale;
                    self.phase_time = 0.0;
                }
            }
            BreathPhase::Exhale => {
                if self.phase_time >= self.exhale_duration {
                    self.phase = BreathPhase::Inhale;
                    self.phase_time = 0.0;
                    self.total_cycles += 1;
                }
            }
        }
    }

    /// Render the breathing guide
    pub fn render(&self, buffer: &mut FrameBuffer) {
        if !self.active {
            return;
        }

        // Check minimum terminal size
        if buffer.height < 15 || buffer.width < 30 {
            return;
        }

        let center_x = buffer.width / 2;
        let center_y = buffer.height / 2;

        // Calculate current visual properties based on phase
        let (radius, intensity) = self.calculate_visual_properties();

        // Draw the breathing circle
        self.draw_circle(buffer, center_x, center_y, radius, intensity);

        // Draw phase text
        self.draw_phase_text(buffer, center_x, center_y);

        // Draw cycle counter
        self.draw_cycle_counter(buffer, center_x, center_y);
    }

    /// Check if overlay is active
    pub fn is_active(&self) -> bool {
        self.active
    }

    /// Toggle overlay on/off
    pub fn toggle(&mut self) {
        self.active = !self.active;

        // Reset state when activating
        if self.active {
            self.phase = BreathPhase::Inhale;
            self.phase_time = 0.0;
            self.total_cycles = 0;
        }
    }

    /// Calculate radius and intensity based on current phase and time
    fn calculate_visual_properties(&self) -> (f64, f64) {
        match self.phase {
            BreathPhase::Inhale => {
                // Expand from min to max radius
                let progress = self.phase_time / self.inhale_duration;
                let radius = self.min_radius + (self.max_radius - self.min_radius) * progress;
                let intensity = 0.3 + 0.7 * progress; // Fade from dim to bright
                (radius, intensity)
            }
            BreathPhase::Hold => {
                // Stay at max size, gentle pulse
                let pulse = (self.phase_time * 2.0).sin() * 0.15 + 0.85;
                (self.max_radius, pulse)
            }
            BreathPhase::Exhale => {
                // Shrink from max to min radius
                let progress = self.phase_time / self.exhale_duration;
                let radius = self.max_radius - (self.max_radius - self.min_radius) * progress;
                let intensity = 1.0 - 0.7 * progress; // Fade from bright to dim
                (radius, intensity)
            }
        }
    }

    /// Draw the breathing circle
    fn draw_circle(
        &self,
        buffer: &mut FrameBuffer,
        cx: usize,
        cy: usize,
        radius: f64,
        intensity: f64,
    ) {
        // Choose character based on intensity
        let ch = if intensity > 0.7 {
            '●'
        } else if intensity > 0.4 {
            '•'
        } else {
            '·'
        };

        // Calculate color based on intensity (teal/cyan)
        let base_r = 100;
        let base_g = 200;
        let base_b = 200;

        let r = (base_r as f64 * intensity) as u8;
        let g = (base_g as f64 * intensity) as u8;
        let b = (base_b as f64 * intensity) as u8;

        let color = Color::Rgb { r, g, b };

        // Draw circle using parametric equations
        let num_points = (radius * 20.0) as usize; // More points for larger circles

        for i in 0..num_points {
            let angle = 2.0 * std::f64::consts::PI * (i as f64) / (num_points as f64);

            // Account for character aspect ratio (characters are taller than wide)
            let x = cx as f64 + radius * 2.0 * angle.cos();
            let y = cy as f64 + radius * angle.sin();

            let x = x.round() as usize;
            let y = y.round() as usize;

            // Check bounds
            if x < buffer.width && y < buffer.height {
                // Preserve existing background
                let bg = buffer.get_back(x, y).bg;
                buffer.set(x, y, Cell { ch, fg: color, bg });
            }
        }
    }

    /// Draw the current phase text
    fn draw_phase_text(&self, buffer: &mut FrameBuffer, cx: usize, cy: usize) {
        let text = match self.phase {
            BreathPhase::Inhale => "inhale...",
            BreathPhase::Hold => "hold...",
            BreathPhase::Exhale => "exhale...",
        };

        let color = Color::Rgb {
            r: 150,
            g: 220,
            b: 220,
        };

        // Position text below the circle
        let text_y = cy + 8;

        // Center the text
        if text_y < buffer.height && cx >= text.len() / 2 {
            let start_x = cx - text.len() / 2;

            for (i, ch) in text.chars().enumerate() {
                let x = start_x + i;
                if x < buffer.width {
                    let bg = buffer.get_back(x, text_y).bg;
                    buffer.set(x, text_y, Cell { ch, fg: color, bg });
                }
            }
        }
    }

    /// Draw the cycle counter
    fn draw_cycle_counter(&self, buffer: &mut FrameBuffer, cx: usize, cy: usize) {
        let text = format!("cycle {}/∞", self.total_cycles);
        let color = Color::Rgb {
            r: 100,
            g: 180,
            b: 180,
        };

        // Position below phase text
        let text_y = cy + 10;

        // Center the text
        if text_y < buffer.height && cx >= text.len() / 2 {
            let start_x = cx - text.len() / 2;

            for (i, ch) in text.chars().enumerate() {
                let x = start_x + i;
                if x < buffer.width {
                    let bg = buffer.get_back(x, text_y).bg;
                    buffer.set(x, text_y, Cell { ch, fg: color, bg });
                }
            }
        }
    }
}

impl Default for BreathingOverlay {
    fn default() -> Self {
        Self::new()
    }
}
