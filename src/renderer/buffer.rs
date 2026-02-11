use crossterm::style::Color;

#[derive(Clone, Copy, PartialEq)]
pub struct Cell {
    pub ch: char,
    pub fg: Color,
    pub bg: Color,
}

impl Default for Cell {
    fn default() -> Self {
        Self {
            ch: ' ',
            fg: Color::Reset,
            bg: Color::Reset,
        }
    }
}

pub struct FrameBuffer {
    pub width: usize,
    pub height: usize,
    pub front: Vec<Cell>,
    pub back: Vec<Cell>,
    pub first_frame: bool,
}

impl FrameBuffer {
    pub fn new(width: usize, height: usize) -> Self {
        let size = width * height;
        Self {
            width,
            height,
            front: vec![Cell::default(); size],
            back: vec![Cell::default(); size],
            first_frame: true,
        }
    }

    pub fn set(&mut self, x: usize, y: usize, cell: Cell) {
        if x < self.width && y < self.height {
            self.back[y * self.width + x] = cell;
        }
    }

    pub fn get_back(&self, x: usize, y: usize) -> Cell {
        if x < self.width && y < self.height {
            self.back[y * self.width + x]
        } else {
            Cell::default()
        }
    }

    pub fn clear_back_with_bg(&mut self, bg: Color) {
        for cell in self.back.iter_mut() {
            *cell = Cell {
                ch: ' ',
                fg: Color::Reset,
                bg,
            };
        }
    }

    /// Returns iterator of (x, y, &Cell) for cells that differ between front and back
    pub fn diff(&self) -> Vec<(usize, usize, &Cell)> {
        if self.first_frame {
            // On first frame, emit everything
            return self
                .back
                .iter()
                .enumerate()
                .map(|(i, cell)| (i % self.width, i / self.width, cell))
                .collect();
        }
        let mut changes = Vec::new();
        for (i, (front, back)) in self.front.iter().zip(self.back.iter()).enumerate() {
            if front != back {
                let x = i % self.width;
                let y = i / self.width;
                changes.push((x, y, back));
            }
        }
        changes
    }

    pub fn swap(&mut self) {
        std::mem::swap(&mut self.front, &mut self.back);
        self.first_frame = false;
    }
}
