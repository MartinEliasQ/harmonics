use crate::renderer::buffer::{Cell, FrameBuffer};
use crossterm::style::Color;

/// Focus/Pomodoro timer overlay that renders on top of any scene
pub struct FocusOverlay {
    state: TimerState,
    total_duration_secs: f64,
    bell_pending: bool,
}

enum TimerState {
    Running { remaining_secs: f64 },
    Complete { display_time: f64 },
    Done,
}

impl FocusOverlay {
    /// Create a new focus timer with the given duration in minutes
    pub fn new(duration_minutes: u32) -> Self {
        let total_duration_secs = (duration_minutes as f64) * 60.0;
        Self {
            state: TimerState::Running {
                remaining_secs: total_duration_secs,
            },
            total_duration_secs,
            bell_pending: false,
        }
    }

    /// Update the timer state
    pub fn update(&mut self, dt: f64) {
        match &mut self.state {
            TimerState::Running { remaining_secs } => {
                *remaining_secs -= dt;
                if *remaining_secs <= 0.0 {
                    self.state = TimerState::Complete { display_time: 0.0 };
                    self.bell_pending = true;
                }
            }
            TimerState::Complete { display_time } => {
                *display_time += dt;
                if *display_time >= 10.0 {
                    self.state = TimerState::Done;
                }
            }
            TimerState::Done => {}
        }
    }

    /// Render the overlay onto the framebuffer
    pub fn render(&self, buffer: &mut FrameBuffer) {
        match &self.state {
            TimerState::Running { remaining_secs } => {
                self.render_countdown(buffer, *remaining_secs);
            }
            TimerState::Complete { display_time } => {
                self.render_complete(buffer, *display_time);
            }
            TimerState::Done => {}
        }
    }

    /// Check if the overlay is currently active
    pub fn is_active(&self) -> bool {
        !matches!(self.state, TimerState::Done)
    }

    /// Check if terminal bell should be rung (returns true once, then false)
    pub fn bell_pending(&mut self) -> bool {
        if self.bell_pending {
            self.bell_pending = false;
            true
        } else {
            false
        }
    }

    /// Render the countdown timer in the top-right corner
    fn render_countdown(&self, buffer: &mut FrameBuffer, remaining_secs: f64) {
        let time_str = Self::format_time(remaining_secs);
        let dim_color = Color::Rgb {
            r: 120,
            g: 120,
            b: 130,
        };

        // Position in top-right corner with some padding
        let x_offset = if buffer.width > time_str.len() + 2 {
            buffer.width - time_str.len() - 2
        } else {
            0
        };
        let y_offset = 1;

        // Render time string
        for (i, ch) in time_str.chars().enumerate() {
            let x = x_offset + i;
            if x < buffer.width && y_offset < buffer.height {
                let bg = buffer.get_back(x, y_offset).bg;
                buffer.set(
                    x,
                    y_offset,
                    Cell {
                        ch,
                        fg: dim_color,
                        bg,
                    },
                );
            }
        }

        // Render progress bar below timer
        self.render_progress_bar(
            buffer,
            remaining_secs,
            x_offset,
            y_offset + 1,
            time_str.len(),
        );
    }

    /// Render a small progress bar showing elapsed/total ratio
    fn render_progress_bar(
        &self,
        buffer: &mut FrameBuffer,
        remaining_secs: f64,
        x_offset: usize,
        y_offset: usize,
        width: usize,
    ) {
        if y_offset >= buffer.height {
            return;
        }

        let elapsed = self.total_duration_secs - remaining_secs;
        let progress = (elapsed / self.total_duration_secs).clamp(0.0, 1.0);
        let filled_width = (width as f64 * progress) as usize;

        let dim_color = Color::Rgb {
            r: 120,
            g: 120,
            b: 130,
        };

        for i in 0..width {
            let x = x_offset + i;
            if x < buffer.width {
                let bg = buffer.get_back(x, y_offset).bg;
                let ch = if i < filled_width { '█' } else { '░' };
                buffer.set(
                    x,
                    y_offset,
                    Cell {
                        ch,
                        fg: dim_color,
                        bg,
                    },
                );
            }
        }
    }

    /// Render the completion message in the center of the screen
    fn render_complete(&self, buffer: &mut FrameBuffer, display_time: f64) {
        let alpha = 1.0 - (display_time / 10.0).clamp(0.0, 1.0);
        if alpha <= 0.0 {
            return;
        }

        // Calculate faded color based on alpha
        let base_color = Color::Rgb {
            r: 220,
            g: 180,
            b: 100,
        };
        let fg = self.fade_color(base_color, alpha);

        let lines = [
            "✦ focus complete ✦",
            &format!(
                "{} of focused time",
                Self::format_time(self.total_duration_secs)
            ),
            "take a break",
        ];

        // Calculate center position
        let center_y = buffer.height / 2;
        let start_y = center_y.saturating_sub(1);

        for (i, line) in lines.iter().enumerate() {
            let y = start_y + i;
            if y >= buffer.height {
                continue;
            }

            let x_offset = if buffer.width > line.len() {
                (buffer.width - line.len()) / 2
            } else {
                0
            };

            for (j, ch) in line.chars().enumerate() {
                let x = x_offset + j;
                if x < buffer.width {
                    let bg = buffer.get_back(x, y).bg;
                    buffer.set(x, y, Cell { ch, fg, bg });
                }
            }
        }
    }

    /// Format seconds as MM:SS
    fn format_time(secs: f64) -> String {
        let total_secs = secs.max(0.0) as u32;
        let minutes = total_secs / 60;
        let seconds = total_secs % 60;
        format!("{:02}:{:02}", minutes, seconds)
    }

    /// Fade a color by the given alpha value (0.0 = fully transparent, 1.0 = fully opaque)
    fn fade_color(&self, color: Color, alpha: f64) -> Color {
        match color {
            Color::Rgb { r, g, b } => {
                let fade = alpha.clamp(0.0, 1.0);
                Color::Rgb {
                    r: (r as f64 * fade) as u8,
                    g: (g as f64 * fade) as u8,
                    b: (b as f64 * fade) as u8,
                }
            }
            _ => color,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_timer_creation() {
        let timer = FocusOverlay::new(25);
        assert!(timer.is_active());
    }

    #[test]
    fn test_timer_countdown() {
        let mut timer = FocusOverlay::new(1); // 1 minute = 60 seconds
        assert!(timer.is_active());

        // Update for 30 seconds
        timer.update(30.0);
        assert!(timer.is_active());

        // Update for another 30 seconds — timer completes but remains active for display
        timer.update(30.0);
        assert!(timer.is_active());
    }

    #[test]
    fn test_bell_pending() {
        let mut timer = FocusOverlay::new(1);
        assert!(!timer.bell_pending());

        // Complete the timer
        timer.update(60.0);
        assert!(timer.bell_pending()); // Should be true once
        assert!(!timer.bell_pending()); // Should be false after that
    }

    #[test]
    fn test_format_time() {
        assert_eq!(FocusOverlay::format_time(0.0), "00:00");
        assert_eq!(FocusOverlay::format_time(59.0), "00:59");
        assert_eq!(FocusOverlay::format_time(60.0), "01:00");
        assert_eq!(FocusOverlay::format_time(125.0), "02:05");
        assert_eq!(FocusOverlay::format_time(1500.0), "25:00");
    }

    #[test]
    fn test_complete_fade_out() {
        let mut timer = FocusOverlay::new(1);

        // Complete the timer
        timer.update(60.0);
        assert!(timer.is_active());

        // Wait through the 10-second display time
        timer.update(10.0);
        assert!(!timer.is_active());
    }
}
