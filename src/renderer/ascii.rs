use super::buffer::{Cell, FrameBuffer};
use crossterm::style::Color;

/// ASCII density ramp from darkest to lightest
const ASCII_RAMP: &[u8] = b" .:-=+*#%@";

pub struct AsciiCanvas {
    pub width: usize,
    pub height: usize,
    intensity: Vec<f64>,
    fg_colors: Vec<Color>,
    bg: Color,
}

impl AsciiCanvas {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            intensity: vec![0.0; width * height],
            fg_colors: vec![Color::White; width * height],
            bg: Color::Reset,
        }
    }

    pub fn set_bg(&mut self, bg: Color) {
        self.bg = bg;
    }

    pub fn set(&mut self, x: usize, y: usize, value: f64, fg: Color) {
        if x < self.width && y < self.height {
            let idx = y * self.width + x;
            self.intensity[idx] = value.clamp(0.0, 1.0);
            self.fg_colors[idx] = fg;
        }
    }

    pub fn blit(&self, buffer: &mut FrameBuffer) {
        for y in 0..self.height.min(buffer.height) {
            for x in 0..self.width.min(buffer.width) {
                let idx = y * self.width + x;
                let val = self.intensity[idx];
                let ci = ((val * (ASCII_RAMP.len() - 1) as f64) as usize).min(ASCII_RAMP.len() - 1);
                buffer.set(
                    x,
                    y,
                    Cell {
                        ch: ASCII_RAMP[ci] as char,
                        fg: self.fg_colors[idx],
                        bg: self.bg,
                    },
                );
            }
        }
    }
}
