use crate::color::palettes::Palette;
use crate::renderer::ascii::AsciiCanvas;
use crate::renderer::block::BlockCanvas;
use crate::renderer::braille::BrailleCanvas;
use crate::renderer::buffer::FrameBuffer;
use crate::scene::base::SceneBase;
use crate::scene::{RenderMode, Scene};
use rand::Rng;

struct ZoomTarget {
    x: f64,
    y: f64,
    _name: &'static str,
}

const ZOOM_TARGETS: &[ZoomTarget] = &[
    ZoomTarget {
        x: -0.747,
        y: 0.1,
        _name: "seahorse",
    },
    ZoomTarget {
        x: 0.281,
        y: 0.01,
        _name: "elephant",
    },
    ZoomTarget {
        x: -0.0452,
        y: 0.9868,
        _name: "spiral",
    },
    ZoomTarget {
        x: -1.749,
        y: 0.0,
        _name: "mini",
    },
];

pub struct FractalScene {
    base: SceneBase,
    zoom: f64,
    target_idx: usize,
    center_x: f64,
    center_y: f64,
    max_zoom: f64,
    base_max_iter: u32,
    use_julia: bool,
    julia_cx: f64,
    julia_cy: f64,
}

impl FractalScene {
    pub fn new() -> Self {
        Self {
            base: SceneBase::new(),
            zoom: 1.0,
            target_idx: 0,
            center_x: ZOOM_TARGETS[0].x,
            center_y: ZOOM_TARGETS[0].y,
            max_zoom: 1e12,
            base_max_iter: 80,
            use_julia: false,
            julia_cx: -0.7269,
            julia_cy: 0.1889,
        }
    }

    fn max_iter(&self) -> u32 {
        let extra = if self.zoom > 1.0 {
            (self.zoom.ln() * 12.0) as u32
        } else {
            0
        };
        (self.base_max_iter + extra).min(500)
    }

    fn mandelbrot_smooth(&self, cx: f64, cy: f64, max_iter: u32) -> f64 {
        let mut zx = 0.0_f64;
        let mut zy = 0.0_f64;
        let mut i = 0u32;

        while i < max_iter {
            let zx2 = zx * zx;
            let zy2 = zy * zy;
            if zx2 + zy2 > 256.0 {
                // Smooth coloring: iteration + 1 - ln(ln(|z|)) / ln(2)
                let log_zn = (zx2 + zy2).ln() / 2.0;
                let nu = (log_zn / 2.0_f64.ln()).ln() / 2.0_f64.ln();
                return i as f64 + 1.0 - nu;
            }
            zy = 2.0 * zx * zy + cy;
            zx = zx2 - zy2 + cx;
            i += 1;
        }
        max_iter as f64
    }

    fn julia_smooth(&self, mut zx: f64, mut zy: f64, max_iter: u32) -> f64 {
        let cx = self.julia_cx;
        let cy = self.julia_cy;
        let mut i = 0u32;

        while i < max_iter {
            let zx2 = zx * zx;
            let zy2 = zy * zy;
            if zx2 + zy2 > 256.0 {
                let log_zn = (zx2 + zy2).ln() / 2.0;
                let nu = (log_zn / 2.0_f64.ln()).ln() / 2.0_f64.ln();
                return i as f64 + 1.0 - nu;
            }
            zy = 2.0 * zx * zy + cy;
            zx = zx2 - zy2 + cx;
            i += 1;
        }
        max_iter as f64
    }

    fn compute(&self, cx: f64, cy: f64, max_iter: u32) -> f64 {
        if self.use_julia {
            self.julia_smooth(cx, cy, max_iter)
        } else {
            self.mandelbrot_smooth(cx, cy, max_iter)
        }
    }
}

impl Scene for FractalScene {
    fn init(&mut self, width: usize, height: usize, mode: RenderMode) {
        self.base.init(width, height, mode);
        self.zoom = 1.0;

        let mut rng = rand::thread_rng();
        self.target_idx = rng.gen::<usize>() % ZOOM_TARGETS.len();
        self.center_x = ZOOM_TARGETS[self.target_idx].x;
        self.center_y = ZOOM_TARGETS[self.target_idx].y;
        self.use_julia = false;
    }

    fn update(&mut self, dt: f64, _palette: &Palette, _brightness: f64) {
        self.base.time += dt;

        // Gentle continuous zoom
        self.zoom *= 1.0 + 0.4 * dt;

        // When zoom is very deep, cycle to the next target
        if self.zoom > self.max_zoom {
            self.zoom = 1.0;
            self.target_idx = (self.target_idx + 1) % ZOOM_TARGETS.len();
            self.center_x = ZOOM_TARGETS[self.target_idx].x;
            self.center_y = ZOOM_TARGETS[self.target_idx].y;
            // Toggle between Mandelbrot and Julia every other target
            self.use_julia = !self.use_julia;
        }
    }

    fn render(&self, buffer: &mut FrameBuffer, palette: &Palette, brightness: f64) {
        let bg = palette.bg_color(brightness);
        let max_iter = self.max_iter();

        // Scale in complex plane: initial view spans ~3.0 units, shrinks with zoom
        let scale = 3.0 / self.zoom;

        match self.base.mode {
            RenderMode::Braille => {
                let mut canvas = BrailleCanvas::new(self.base.width, self.base.height);
                canvas.set_bg(bg);

                let pw = canvas.pixel_width;
                let ph = canvas.pixel_height;
                let aspect_px = pw as f64 / ph as f64;

                for py in 0..ph {
                    for px in 0..pw {
                        let cx = self.center_x + (px as f64 / pw as f64 - 0.5) * scale * aspect_px;
                        let cy = self.center_y + (py as f64 / ph as f64 - 0.5) * scale;

                        let smooth = self.compute(cx, cy, max_iter);

                        if smooth < max_iter as f64 {
                            let t = (smooth / max_iter as f64 * 3.0).fract();
                            let fg = palette.sample(t, brightness);
                            canvas.set_pixel_colored(px, py, fg);
                        }
                    }
                }

                canvas.blit(buffer);
            }

            RenderMode::Block => {
                let mut canvas = BlockCanvas::new(self.base.width, self.base.height);
                canvas.set_bg(bg);

                // Terminal characters are roughly twice as tall as wide
                let char_aspect = self.base.width as f64 / self.base.height as f64 * 2.0;

                for y in 0..self.base.height {
                    for x in 0..self.base.width {
                        let cx = self.center_x
                            + (x as f64 / self.base.width as f64 - 0.5) * scale * char_aspect;
                        let cy = self.center_y + (y as f64 / self.base.height as f64 - 0.5) * scale;

                        let smooth = self.compute(cx, cy, max_iter);

                        if smooth < max_iter as f64 {
                            let t = (smooth / max_iter as f64 * 3.0).fract();
                            let intensity = t;
                            let fg = palette.sample(t, brightness);
                            canvas.set(x, y, intensity, fg);
                        }
                    }
                }

                canvas.blit(buffer);
            }

            RenderMode::Ascii => {
                let mut canvas = AsciiCanvas::new(self.base.width, self.base.height);
                canvas.set_bg(bg);

                let char_aspect = self.base.width as f64 / self.base.height as f64 * 2.0;

                for y in 0..self.base.height {
                    for x in 0..self.base.width {
                        let cx = self.center_x
                            + (x as f64 / self.base.width as f64 - 0.5) * scale * char_aspect;
                        let cy = self.center_y + (y as f64 / self.base.height as f64 - 0.5) * scale;

                        let smooth = self.compute(cx, cy, max_iter);

                        if smooth < max_iter as f64 {
                            let t = (smooth / max_iter as f64 * 3.0).fract();
                            let intensity = t;
                            let fg = palette.sample(t, brightness);
                            canvas.set(x, y, intensity, fg);
                        }
                    }
                }

                canvas.blit(buffer);
            }
        }
    }

    fn resize(&mut self, width: usize, height: usize) {
        self.base.width = width;
        self.base.height = height;
    }

    fn name(&self) -> &str {
        "mandelbrot"
    }

    fn description(&self) -> &str {
        "Mandelbrot/Julia set fractal zoom"
    }
}

inventory::submit! {
    crate::scene::SceneEntry { factory: || Box::new(FractalScene::new()) }
}
