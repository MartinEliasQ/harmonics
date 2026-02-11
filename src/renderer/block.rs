use super::buffer::{Cell, FrameBuffer};
use crossterm::style::Color;

/// Maps a 0.0-1.0 intensity value to a block character
const BLOCK_CHARS: [char; 5] = [' ', '\u{2591}', '\u{2592}', '\u{2593}', '\u{2588}'];

pub struct BlockCanvas {
    pub width: usize,
    pub height: usize,
    /// Intensity 0.0-1.0 per cell
    intensity: Vec<f64>,
    fg_colors: Vec<Color>,
    bg: Color,
}

impl BlockCanvas {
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
                let ci = ((val * 4.0) as usize).min(4);
                buffer.set(
                    x,
                    y,
                    Cell {
                        ch: BLOCK_CHARS[ci],
                        fg: self.fg_colors[idx],
                        bg: self.bg,
                    },
                );
            }
        }
    }
}
