use super::buffer::{Cell, FrameBuffer};
use crossterm::style::Color;

/// Braille dot positions within a 2x4 grid per character:
/// (0,0)=dot1  (1,0)=dot4
/// (0,1)=dot2  (1,1)=dot5
/// (0,2)=dot3  (1,2)=dot6
/// (0,3)=dot7  (1,3)=dot8
const DOT_MAP: [[u8; 4]; 2] = [
    [0x01, 0x02, 0x04, 0x40], // left column (x=0): dots 1,2,3,7
    [0x08, 0x10, 0x20, 0x80], // right column (x=1): dots 4,5,6,8
];

const BRAILLE_BASE: u32 = 0x2800;

pub struct BrailleCanvas {
    /// Width in pixels (2x terminal columns)
    pub pixel_width: usize,
    /// Height in pixels (4x terminal rows)
    pub pixel_height: usize,
    /// Terminal columns
    pub cols: usize,
    /// Terminal rows
    pub rows: usize,
    /// Dot data per character cell (cols * rows)
    dots: Vec<u8>,
    /// Foreground color per character cell
    fg_colors: Vec<Color>,
    /// Background color
    bg: Color,
}

impl BrailleCanvas {
    pub fn new(cols: usize, rows: usize) -> Self {
        Self {
            pixel_width: cols * 2,
            pixel_height: rows * 4,
            cols,
            rows,
            dots: vec![0; cols * rows],
            fg_colors: vec![Color::White; cols * rows],
            bg: Color::Reset,
        }
    }

    pub fn clear(&mut self) {
        for d in self.dots.iter_mut() {
            *d = 0;
        }
        for c in self.fg_colors.iter_mut() {
            *c = Color::White;
        }
    }

    pub fn set_bg(&mut self, bg: Color) {
        self.bg = bg;
    }

    pub fn set_pixel_colored(&mut self, px: usize, py: usize, fg: Color) {
        if px >= self.pixel_width || py >= self.pixel_height {
            return;
        }
        let col = px / 2;
        let row = py / 4;
        let dx = px % 2;
        let dy = py % 4;
        let idx = row * self.cols + col;
        self.dots[idx] |= DOT_MAP[dx][dy];
        // Last color wins for this cell
        self.fg_colors[idx] = fg;
    }

    /// Blit the braille canvas to a FrameBuffer
    pub fn blit(&self, buffer: &mut FrameBuffer) {
        for row in 0..self.rows.min(buffer.height) {
            for col in 0..self.cols.min(buffer.width) {
                let idx = row * self.cols + col;
                let dot_byte = self.dots[idx];
                let ch = if dot_byte == 0 {
                    ' '
                } else {
                    char::from_u32(BRAILLE_BASE + dot_byte as u32).unwrap_or(' ')
                };
                buffer.set(
                    col,
                    row,
                    Cell {
                        ch,
                        fg: self.fg_colors[idx],
                        bg: self.bg,
                    },
                );
            }
        }
    }

    pub fn resize(&mut self, cols: usize, rows: usize) {
        self.cols = cols;
        self.rows = rows;
        self.pixel_width = cols * 2;
        self.pixel_height = rows * 4;
        self.dots = vec![0; cols * rows];
        self.fg_colors = vec![Color::White; cols * rows];
    }

    /// Draw a line using Bresenham's algorithm
    pub fn draw_line(&mut self, x0: f64, y0: f64, x1: f64, y1: f64, fg: Color) {
        let mut x0 = x0 as i32;
        let mut y0 = y0 as i32;
        let x1 = x1 as i32;
        let y1 = y1 as i32;

        let dx = (x1 - x0).abs();
        let dy = -(y1 - y0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;

        loop {
            if x0 >= 0 && y0 >= 0 {
                self.set_pixel_colored(x0 as usize, y0 as usize, fg);
            }
            if x0 == x1 && y0 == y1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x0 += sx;
            }
            if e2 <= dx {
                err += dx;
                y0 += sy;
            }
        }
    }
}
