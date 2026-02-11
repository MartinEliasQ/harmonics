use crate::color::palettes::Palette;
use crate::renderer::braille::BrailleCanvas;
use crate::renderer::buffer::{Cell, FrameBuffer};
use crate::scene::base::SceneBase;
use crate::scene::{RenderMode, Scene};
use rand::Rng;

pub struct Sandpile {
    grid: Vec<Vec<i32>>,
    toppled: Vec<Vec<bool>>,
    grid_w: usize,
    grid_h: usize,
    base: SceneBase,
    center_x: usize,
    center_y: usize,
}

impl Sandpile {
    pub fn new() -> Self {
        Self {
            grid: Vec::new(),
            toppled: Vec::new(),
            grid_w: 0,
            grid_h: 0,
            base: SceneBase::new(),
            center_x: 0,
            center_y: 0,
        }
    }

    fn initialize_grid(&mut self, width: usize, height: usize) {
        self.grid_w = width;
        self.grid_h = height;
        self.center_x = width / 2;
        self.center_y = height / 2;

        self.grid = vec![vec![0; width]; height];
        self.toppled = vec![vec![false; width]; height];
    }

    fn add_grains(&mut self, count: i32) {
        let mut rng = rand::thread_rng();

        // Add grains near center with slight randomness
        let offset_range = 2;
        let x = (self.center_x as i32 + rng.gen_range(-offset_range..=offset_range))
            .max(0)
            .min(self.grid_w as i32 - 1) as usize;
        let y = (self.center_y as i32 + rng.gen_range(-offset_range..=offset_range))
            .max(0)
            .min(self.grid_h as i32 - 1) as usize;

        self.grid[y][x] += count;
    }

    fn topple_step(&mut self) -> bool {
        let mut changed = false;
        let mut new_grid = self.grid.clone();

        // Clear toppled flags
        for row in &mut self.toppled {
            for cell in row {
                *cell = false;
            }
        }

        for y in 0..self.grid_h {
            for x in 0..self.grid_w {
                if self.grid[y][x] >= 4 {
                    changed = true;
                    let grains = self.grid[y][x];
                    let topples = grains / 4;

                    new_grid[y][x] = grains % 4;
                    self.toppled[y][x] = true;

                    // Distribute to neighbors
                    if x > 0 {
                        new_grid[y][x - 1] += topples;
                    }
                    if x < self.grid_w - 1 {
                        new_grid[y][x + 1] += topples;
                    }
                    if y > 0 {
                        new_grid[y - 1][x] += topples;
                    }
                    if y < self.grid_h - 1 {
                        new_grid[y + 1][x] += topples;
                    }
                }
            }
        }

        self.grid = new_grid;
        changed
    }

    fn stabilize(&mut self) {
        let max_iterations = 1000;
        for _ in 0..max_iterations {
            if !self.topple_step() {
                break;
            }
        }
    }

    fn render_braille(&self, buffer: &mut FrameBuffer, palette: &Palette, brightness: f64) {
        let mut canvas = BrailleCanvas::new(buffer.width, buffer.height);
        let bg = palette.bg_color(brightness);
        canvas.set_bg(bg);

        let scale_x = canvas.pixel_width as f64 / self.grid_w as f64;
        let scale_y = canvas.pixel_height as f64 / self.grid_h as f64;

        for y in 0..self.grid_h {
            for x in 0..self.grid_w {
                let grains = self.grid[y][x].min(3);
                let toppled = self.toppled[y][x];

                let color = if toppled {
                    palette.sample(1.0, brightness)
                } else {
                    let t = grains as f64 / 3.0;
                    palette.sample(t, brightness)
                };

                // Map to pixel coordinates
                let px_start = (x as f64 * scale_x) as usize;
                let py_start = (y as f64 * scale_y) as usize;
                let px_end = ((x + 1) as f64 * scale_x) as usize;
                let py_end = ((y + 1) as f64 * scale_y) as usize;

                // Draw dots based on grain count or topple status
                let dots = if toppled {
                    8 // Fill completely for toppled cells
                } else {
                    match grains {
                        0 => 0,
                        1 => 2,
                        2 => 4,
                        3 => 6,
                        _ => 8,
                    }
                };

                // Fill the pixel area
                for py in py_start..py_end.min(canvas.pixel_height) {
                    for px in px_start..px_end.min(canvas.pixel_width) {
                        // Draw based on dot density
                        let px_offset = px - px_start;
                        let py_offset = py - py_start;
                        let pixel_index = py_offset * (px_end - px_start) + px_offset;

                        if pixel_index < dots || grains == 3 || toppled {
                            canvas.set_pixel_colored(px, py, color);
                        }
                    }
                }
            }
        }

        canvas.blit(buffer);
    }

    fn render_block(&self, buffer: &mut FrameBuffer, palette: &Palette, brightness: f64) {
        let bg = palette.bg_color(brightness);
        buffer.clear_back_with_bg(bg);

        let scale_x = buffer.width as f64 / self.grid_w as f64;
        let scale_y = buffer.height as f64 / self.grid_h as f64;

        for y in 0..self.grid_h {
            for x in 0..self.grid_w {
                let grains = self.grid[y][x].min(3);
                let toppled = self.toppled[y][x];

                let (ch, color) = if toppled {
                    ('█', palette.sample(1.0, brightness))
                } else {
                    let t = grains as f64 / 3.0;
                    let color = palette.sample(t, brightness);
                    let ch = match grains {
                        0 => ' ',
                        1 => '░',
                        2 => '▒',
                        3 => '▓',
                        _ => '█',
                    };
                    (ch, color)
                };

                // Map to buffer coordinates
                let bx = (x as f64 * scale_x) as usize;
                let by = (y as f64 * scale_y) as usize;

                if bx < buffer.width && by < buffer.height {
                    buffer.set(bx, by, Cell { ch, fg: color, bg });
                }
            }
        }
    }

    fn render_ascii(&self, buffer: &mut FrameBuffer, palette: &Palette, brightness: f64) {
        let bg = palette.bg_color(brightness);
        buffer.clear_back_with_bg(bg);

        let scale_x = buffer.width as f64 / self.grid_w as f64;
        let scale_y = buffer.height as f64 / self.grid_h as f64;

        for y in 0..self.grid_h {
            for x in 0..self.grid_w {
                let grains = self.grid[y][x].min(3);
                let toppled = self.toppled[y][x];

                let (ch, color) = if toppled {
                    ('@', palette.sample(1.0, brightness))
                } else {
                    let t = grains as f64 / 3.0;
                    let color = palette.sample(t, brightness);
                    let ch = match grains {
                        0 => ' ',
                        1 => '.',
                        2 => '+',
                        3 => '#',
                        _ => '@',
                    };
                    (ch, color)
                };

                // Map to buffer coordinates
                let bx = (x as f64 * scale_x) as usize;
                let by = (y as f64 * scale_y) as usize;

                if bx < buffer.width && by < buffer.height {
                    buffer.set(bx, by, Cell { ch, fg: color, bg });
                }
            }
        }
    }
}

impl Scene for Sandpile {
    fn init(&mut self, width: usize, height: usize, mode: RenderMode) {
        self.base.init(width, height, mode);

        let (gw, gh) = match mode {
            RenderMode::Braille => ((width * 2).min(200), (height * 4).min(200)),
            RenderMode::Block | RenderMode::Ascii => (width.max(10), height.max(10)),
        };
        self.initialize_grid(gw, gh);
    }

    fn update(&mut self, _dt: f64, _palette: &Palette, _brightness: f64) {
        let mut rng = rand::thread_rng();
        let grains = rng.gen_range(5..=20);

        self.add_grains(grains);
        self.stabilize();
    }

    fn render(&self, buffer: &mut FrameBuffer, palette: &Palette, brightness: f64) {
        match self.base.mode {
            RenderMode::Braille => self.render_braille(buffer, palette, brightness),
            RenderMode::Block => self.render_block(buffer, palette, brightness),
            RenderMode::Ascii => self.render_ascii(buffer, palette, brightness),
        }
    }

    fn resize(&mut self, width: usize, height: usize) {
        self.init(width, height, self.base.mode);
    }

    fn name(&self) -> &str {
        "sandpile"
    }

    fn description(&self) -> &str {
        "Abelian sandpile (fractal avalanche patterns)"
    }
}

impl Default for Sandpile {
    fn default() -> Self {
        Self::new()
    }
}

inventory::submit! {
    crate::scene::SceneEntry { factory: || Box::new(Sandpile::new()) }
}
