use crate::color::palettes::Palette;
use crate::color::utils::{hsl_to_rgb, rgb};
use crate::renderer::braille::BrailleCanvas;
use crate::renderer::buffer::{Cell, FrameBuffer};
use crate::scene::base::SceneBase;
use crate::scene::{RenderMode, Scene};
use crossterm::style::Color;
use rand::Rng;
use std::f64::consts::TAU;

// ---------------------------------------------------------------------------
// DtMF constellation bitmap (23 columns x 7 rows)
// D(5) + gap(2) + t(3) + gap(2) + M(5) + gap(2) + F(4) = 23
// ---------------------------------------------------------------------------

const DTMF_W: usize = 23;
const DTMF_H: usize = 7;

#[rustfmt::skip]
const DTMF_BITMAP: [[u8; DTMF_W]; DTMF_H] = [
    [1,1,1,1,0, 0,0, 0,1,0, 0,0, 1,0,0,0,1, 0,0, 1,1,1,1],
    [1,0,0,0,1, 0,0, 0,1,0, 0,0, 1,1,0,1,1, 0,0, 1,0,0,0],
    [1,0,0,0,1, 0,0, 1,1,1, 0,0, 1,0,1,0,1, 0,0, 1,0,0,0],
    [1,0,0,0,1, 0,0, 0,1,0, 0,0, 1,0,1,0,1, 0,0, 1,1,1,0],
    [1,0,0,0,1, 0,0, 0,1,0, 0,0, 1,0,0,0,1, 0,0, 1,0,0,0],
    [1,0,0,0,1, 0,0, 0,1,0, 0,0, 1,0,0,0,1, 0,0, 1,0,0,0],
    [1,1,1,1,0, 0,0, 0,1,1, 0,0, 1,0,0,0,1, 0,0, 1,0,0,0],
];

// ---------------------------------------------------------------------------
// Flag definitions — 6x4 pixel micro-flags for every Americas nation
// ---------------------------------------------------------------------------

const FLAG_W: usize = 6;
const FLAG_H: usize = 4;
const FLAG_GAP: usize = 2;
const FLAG_SCROLL_SPEED: f64 = 8.0;

type Rgb3 = (u8, u8, u8);
type FlagGrid = [[Rgb3; FLAG_W]; FLAG_H];

// Shared palette
const RED: Rgb3 = (206, 17, 38);
const WHT: Rgb3 = (255, 255, 255);
const BLU: Rgb3 = (0, 56, 168);
const GRN: Rgb3 = (0, 127, 48);
const YEL: Rgb3 = (252, 209, 22);
const LBL: Rgb3 = (117, 170, 219);
const BLK: Rgb3 = (0, 0, 0);
const GLD: Rgb3 = (255, 205, 0);
const AQU: Rgb3 = (0, 171, 194);

/// 2 horizontal stripes (2 rows each)
fn h2(a: Rgb3, b: Rgb3) -> FlagGrid {
    [[a; FLAG_W], [a; FLAG_W], [b; FLAG_W], [b; FLAG_W]]
}
/// 3 horizontal stripes (1-2-1 rows)
fn h3(a: Rgb3, b: Rgb3, c: Rgb3) -> FlagGrid {
    [[a; FLAG_W], [b; FLAG_W], [b; FLAG_W], [c; FLAG_W]]
}
/// 4 horizontal stripes (1 row each)
fn h4(a: Rgb3, b: Rgb3, c: Rgb3, d: Rgb3) -> FlagGrid {
    [[a; FLAG_W], [b; FLAG_W], [c; FLAG_W], [d; FLAG_W]]
}
/// 3 vertical stripes (2 cols each)
fn v3(a: Rgb3, b: Rgb3, c: Rgb3) -> FlagGrid {
    let row = [a, a, b, b, c, c];
    [row; FLAG_H]
}

#[rustfmt::skip]
fn americas_flags() -> Vec<FlagGrid> {
    vec![
        // 1  Puerto Rico — red/white stripes + blue triangle
        [[BLU,RED,RED,RED,RED,RED],[BLU,BLU,WHT,WHT,WHT,WHT],
         [BLU,BLU,RED,RED,RED,RED],[BLU,WHT,WHT,WHT,WHT,WHT]],
        // 2  Canada
        v3(RED, WHT, RED),
        // 3  USA — blue canton + red/white stripes
        [[BLU,BLU,RED,RED,RED,RED],[BLU,BLU,WHT,WHT,WHT,WHT],
         [RED,RED,RED,RED,RED,RED],[WHT,WHT,WHT,WHT,WHT,WHT]],
        // 4  Mexico
        v3(GRN, WHT, RED),
        // 5  Guatemala
        v3(LBL, WHT, LBL),
        // 6  Belize
        h4(RED, BLU, BLU, RED),
        // 7  Honduras
        h3(BLU, WHT, BLU),
        // 8  El Salvador
        h3(BLU, WHT, BLU),
        // 9  Nicaragua
        h3(BLU, WHT, BLU),
        // 10 Costa Rica
        h4(BLU, WHT, RED, BLU),
        // 11 Panama — quartered
        [[WHT,WHT,WHT,RED,RED,RED],[WHT,WHT,WHT,RED,RED,RED],
         [BLU,BLU,BLU,WHT,WHT,WHT],[BLU,BLU,BLU,WHT,WHT,WHT]],
        // 12 Cuba — stripes + red triangle
        [[RED,BLU,BLU,BLU,BLU,BLU],[RED,RED,WHT,WHT,WHT,WHT],
         [RED,RED,BLU,BLU,BLU,BLU],[RED,WHT,WHT,WHT,WHT,WHT]],
        // 13 Jamaica — gold X on green/black
        [[GRN,GLD,GRN,GRN,GLD,GRN],[GLD,GRN,BLK,BLK,GRN,GLD],
         [GLD,GRN,BLK,BLK,GRN,GLD],[GRN,GLD,GRN,GRN,GLD,GRN]],
        // 14 Haiti
        h2(BLU, RED),
        // 15 Dominican Republic — quartered + white cross
        [[BLU,BLU,WHT,RED,RED,RED],[BLU,BLU,WHT,RED,RED,RED],
         [RED,RED,WHT,BLU,BLU,BLU],[RED,RED,WHT,BLU,BLU,BLU]],
        // 16 Bahamas — aqua/gold + black triangle
        [[BLK,AQU,AQU,AQU,AQU,AQU],[BLK,BLK,GLD,GLD,GLD,GLD],
         [BLK,BLK,GLD,GLD,GLD,GLD],[BLK,AQU,AQU,AQU,AQU,AQU]],
        // 17 Trinidad & Tobago — red + black diagonal
        [[RED,BLK,RED,RED,RED,RED],[RED,RED,BLK,RED,RED,RED],
         [RED,RED,RED,BLK,RED,RED],[RED,RED,RED,RED,BLK,RED]],
        // 18 Barbados
        v3(BLU, GLD, BLU),
        // 19 Grenada
        h4(RED, YEL, GRN, RED),
        // 20 St Lucia — light blue + triangle hint
        [[LBL,LBL,LBL,LBL,LBL,LBL],[LBL,LBL,BLK,BLK,LBL,LBL],
         [LBL,LBL,YEL,YEL,LBL,LBL],[LBL,LBL,LBL,LBL,LBL,LBL]],
        // 21 St Vincent
        v3(BLU, GLD, GRN),
        // 22 Antigua & Barbuda
        h4(RED, BLK, BLK, RED),
        // 23 Dominica — green + cross
        [[GRN,GRN,YEL,GRN,GRN,GRN],[YEL,BLK,RED,RED,YEL,GRN],
         [GRN,GRN,YEL,GRN,GRN,GRN],[GRN,GRN,GRN,GRN,GRN,GRN]],
        // 24 St Kitts & Nevis
        [[GRN,GRN,GRN,GRN,GRN,GRN],[GRN,BLK,BLK,YEL,RED,RED],
         [GRN,GRN,BLK,BLK,RED,RED],[RED,RED,RED,RED,RED,RED]],
        // 25 Colombia — yellow half, blue, red
        h4(YEL, YEL, BLU, RED),
        // 26 Venezuela
        h3(YEL, BLU, RED),
        // 27 Guyana — green + golden arrow
        [[GRN,GRN,YEL,RED,GRN,GRN],[GRN,YEL,YEL,YEL,RED,GRN],
         [GRN,YEL,YEL,YEL,RED,GRN],[GRN,GRN,YEL,RED,GRN,GRN]],
        // 28 Suriname
        h4(GRN, WHT, RED, GRN),
        // 29 Ecuador — yellow half, blue, red
        h4(YEL, YEL, BLU, RED),
        // 30 Peru
        v3(RED, WHT, RED),
        // 31 Brazil — green + yellow diamond
        [[GRN,GRN,GRN,GRN,GRN,GRN],[GRN,GRN,YEL,YEL,GRN,GRN],
         [GRN,YEL,YEL,YEL,YEL,GRN],[GRN,GRN,GRN,GRN,GRN,GRN]],
        // 32 Bolivia
        h3(RED, YEL, GRN),
        // 33 Paraguay
        h3(RED, WHT, BLU),
        // 34 Uruguay
        h4(WHT, BLU, WHT, BLU),
        // 35 Chile — blue square + white / red
        [[BLU,BLU,WHT,WHT,WHT,WHT],[BLU,BLU,WHT,WHT,WHT,WHT],
         [RED,RED,RED,RED,RED,RED],[RED,RED,RED,RED,RED,RED]],
        // 36 Argentina
        h3(LBL, WHT, LBL),
    ]
}

// ---------------------------------------------------------------------------
// Scene data structures
// ---------------------------------------------------------------------------

struct Star {
    x: usize,
    y: usize,
    phase: f64,
    speed: f64,
    is_constellation: bool,
}

struct Firefly {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    phase: f64,
    freq: f64,
}

struct ShootingStar {
    x: f64,
    y: f64,
    dx: f64,
    dy: f64,
    life: f64,
    max_life: f64,
}

pub struct CasitaScene {
    base: SceneBase,
    stars: Vec<Star>,
    fireflies: Vec<Firefly>,
    shooting_star: Option<ShootingStar>,
    next_shooting: f64,
    // House geometry (pixel coords)
    house_x: usize,
    house_w: usize,
    house_h: usize,
    porch_w: usize,
    ground_y: usize,
    // Palm trees: (base_x, trunk_height, lean)
    palms: Vec<(f64, f64, f64)>,
    flags: Vec<FlagGrid>,
    flag_scroll: f64,
}

impl CasitaScene {
    pub fn new() -> Self {
        Self {
            base: SceneBase::new(),
            stars: Vec::new(),
            fireflies: Vec::new(),
            shooting_star: None,
            next_shooting: 3.0,
            house_x: 0,
            house_w: 0,
            house_h: 0,
            porch_w: 0,
            ground_y: 0,
            palms: Vec::new(),
            flags: americas_flags(),
            flag_scroll: 0.0,
        }
    }

    fn compute_layout(&mut self) {
        let pw = self.base.pixel_width;
        let ph = self.base.pixel_height;

        self.ground_y = ph * 85 / 100;
        self.house_w = (pw * 28 / 100).max(16);
        self.house_h = (self.house_w * 55 / 100).max(8);
        self.porch_w = self.house_w * 30 / 100;
        self.house_x = pw / 2 - self.house_w / 2;

        // Palm trees
        let trunk_h = (self.house_h as f64 * 1.4).max(12.0);
        self.palms = vec![
            (
                (self.house_x as f64 - trunk_h * 0.4).max(2.0),
                trunk_h,
                -trunk_h * 0.12,
            ),
            (
                (self.house_x + self.house_w + self.porch_w) as f64 + trunk_h * 0.3,
                trunk_h * 0.85,
                trunk_h * 0.15,
            ),
        ];
    }

    fn generate_stars(&mut self) {
        let mut rng = rand::thread_rng();
        let pw = self.base.pixel_width;
        let ph = self.base.pixel_height;
        let sky_h = ph * 60 / 100;

        self.stars.clear();

        // DtMF constellation — scaled 2x in braille for visibility
        let scale: usize = if pw >= 100 { 2 } else { 1 };
        let dtmf_pw = DTMF_W * scale;
        let dtmf_ph = DTMF_H * scale;

        // Centre horizontally, vertically between top and house roof
        let house_top = self.ground_y.saturating_sub(self.house_h);
        let start_x = (pw / 2).saturating_sub(dtmf_pw / 2);
        let start_y = (house_top / 2).saturating_sub(dtmf_ph / 2).max(2);

        for (dy, row) in DTMF_BITMAP.iter().enumerate() {
            for (dx, &pixel) in row.iter().enumerate() {
                if pixel == 1 {
                    for sy in 0..scale {
                        for sx in 0..scale {
                            let px = start_x + dx * scale + sx;
                            let py = start_y + dy * scale + sy;
                            if px < pw && py < ph {
                                self.stars.push(Star {
                                    x: px,
                                    y: py,
                                    phase: rng.gen::<f64>() * TAU,
                                    speed: rng.gen_range(0.8..1.5),
                                    is_constellation: true,
                                });
                            }
                        }
                    }
                }
            }
        }

        // Background stars — avoid DtMF area
        let count = (pw * sky_h / 120).max(30);
        for _ in 0..count {
            let x = rng.gen_range(0..pw);
            let y = rng.gen_range(0..sky_h);
            let near_dtmf = x >= start_x.saturating_sub(3)
                && x < start_x + dtmf_pw + 3
                && y >= start_y.saturating_sub(2)
                && y < start_y + dtmf_ph + 2;
            if !near_dtmf {
                self.stars.push(Star {
                    x,
                    y,
                    phase: rng.gen::<f64>() * TAU,
                    speed: rng.gen_range(1.0..3.0),
                    is_constellation: false,
                });
            }
        }
    }

    fn generate_fireflies(&mut self) {
        let mut rng = rand::thread_rng();
        let pw = self.base.pixel_width as f64;
        let ph = self.base.pixel_height as f64;
        let count = ((pw * ph) / 300.0) as usize;
        let count = count.clamp(20, 80);

        self.fireflies.clear();
        for _ in 0..count {
            self.fireflies.push(Firefly {
                x: rng.gen_range(0.0..pw),
                y: rng.gen_range(ph * 0.3..ph * 0.9),
                vx: rng.gen_range(-4.0..4.0),
                vy: rng.gen_range(-2.0..2.0),
                phase: rng.gen::<f64>() * TAU,
                freq: rng.gen_range(1.5..4.0),
            });
        }
    }

    // --- Braille drawing helpers ---------------------------------------------------

    fn draw_ground_braille(&self, canvas: &mut BrailleCanvas, brightness: f64) {
        let grass_dark = rgb(20, 60, 20, brightness);
        let grass_light = rgb(30, 80, 30, brightness);
        let pw = canvas.pixel_width;
        let ph = canvas.pixel_height;
        for py in self.ground_y..ph {
            let color = if py == self.ground_y {
                grass_light
            } else {
                grass_dark
            };
            for px in 0..pw {
                canvas.set_pixel_colored(px, py, color);
            }
        }
    }

    fn draw_house_braille(&self, canvas: &mut BrailleCanvas, brightness: f64) {
        let hx = self.house_x;
        let hw = self.house_w;
        let hh = self.house_h;
        let gy = self.ground_y;
        let hy = gy.saturating_sub(hh); // wall top
        let pw = canvas.pixel_width;
        let ph = canvas.pixel_height;

        let wall = rgb(255, 175, 185, brightness);
        let roof = rgb(80, 85, 95, brightness);
        let door_c = rgb(120, 70, 80, brightness);
        let arch = rgb(255, 210, 80, brightness);
        let shutter = rgb(90, 60, 40, brightness);
        let win_light = rgb(255, 200, 100, brightness);
        let col_c = rgb(200, 180, 170, brightness);
        let ac = rgb(140, 140, 150, brightness);

        // Main walls
        for py in hy..gy {
            for px in hx..hx + hw {
                if px < pw && py < ph {
                    canvas.set_pixel_colored(px, py, wall);
                }
            }
        }

        // Flat roof (2 px thick, overhangs 1 px)
        let roof_left = hx.saturating_sub(1);
        let roof_right = (hx + hw + 1).min(pw);
        for px in roof_left..roof_right {
            for dy in 0..2 {
                let ry = hy.saturating_sub(1 + dy);
                if ry < ph {
                    canvas.set_pixel_colored(px, ry, roof);
                }
            }
        }

        // Porch / marquesina (right side)
        let porch_h = hh * 40 / 100;
        let porch_top = gy.saturating_sub(porch_h);
        let porch_right = (hx + hw + self.porch_w).min(pw);
        for py in porch_top..gy {
            for px in (hx + hw)..porch_right {
                if px < pw && py < ph {
                    canvas.set_pixel_colored(px, py, wall);
                }
            }
        }
        // Porch roof
        for px in (hx + hw)..porch_right {
            for dy in 0..2 {
                let ry = porch_top.saturating_sub(1 + dy);
                if px < pw && ry < ph {
                    canvas.set_pixel_colored(px, ry, roof);
                }
            }
        }
        // Porch columns
        if self.porch_w > 4 {
            let col_spacing = self.porch_w / 3;
            for i in 1..3 {
                let cx = hx + hw + i * col_spacing;
                if cx < pw {
                    for py in porch_top..gy {
                        if py < ph {
                            canvas.set_pixel_colored(cx, py, col_c);
                        }
                    }
                }
            }
        }

        // Door
        let door_w = (hw / 6).max(2);
        let door_h = (hh * 45 / 100).max(3);
        let door_x = hx + hw / 2 - door_w / 2;
        let door_top = gy.saturating_sub(door_h);
        for py in door_top..gy {
            for px in door_x..door_x + door_w {
                if px < pw && py < ph {
                    canvas.set_pixel_colored(px, py, door_c);
                }
            }
        }

        // Arch above door
        Self::draw_arch(canvas, door_x, door_top.saturating_sub(3), door_w, 3, arch);

        // Windows (two, flanking door)
        let win_w = (hw / 5).max(3);
        let win_h = (hh / 4).max(3);
        let win_y = hy + hh * 25 / 100;

        let lwin_x = hx + hw / 5;
        Self::draw_window(canvas, lwin_x, win_y, win_w, win_h, shutter, win_light);
        Self::draw_arch(canvas, lwin_x, win_y.saturating_sub(3), win_w, 3, arch);

        let rwin_x = hx + hw * 3 / 5;
        Self::draw_window(canvas, rwin_x, win_y, win_w, win_h, shutter, win_light);
        Self::draw_arch(canvas, rwin_x, win_y.saturating_sub(3), win_w, 3, arch);

        // AC unit on roof
        let ac_w = (hw / 8).max(2);
        let ac_h: usize = 3;
        let ac_x = hx + hw * 3 / 4;
        let ac_y = hy.saturating_sub(ac_h + 2);
        for py in ac_y..ac_y + ac_h {
            for px in ac_x..ac_x + ac_w {
                if px < pw && py < ph {
                    canvas.set_pixel_colored(px, py, ac);
                }
            }
        }
    }

    fn draw_arch(canvas: &mut BrailleCanvas, x: usize, y: usize, w: usize, h: usize, color: Color) {
        if w == 0 || h == 0 {
            return;
        }
        let cx = x as f64 + w as f64 / 2.0;
        let bot = y as f64 + h as f64;
        let rx = w as f64 / 2.0;
        let ry = h as f64;
        let pw = canvas.pixel_width;
        let ph = canvas.pixel_height;
        for i in 0..=20 {
            let angle = std::f64::consts::PI * i as f64 / 20.0;
            let px = (cx - rx * angle.cos()) as usize;
            let py = (bot - ry * angle.sin()) as usize;
            if px < pw && py < ph {
                canvas.set_pixel_colored(px, py, color);
            }
        }
    }

    fn draw_window(
        canvas: &mut BrailleCanvas,
        x: usize,
        y: usize,
        w: usize,
        h: usize,
        frame: Color,
        light: Color,
    ) {
        let pw = canvas.pixel_width;
        let ph = canvas.pixel_height;
        // Frame edges
        for px in x..x + w {
            if px < pw {
                if y < ph {
                    canvas.set_pixel_colored(px, y, frame);
                }
                let bot = y + h.saturating_sub(1);
                if bot < ph {
                    canvas.set_pixel_colored(px, bot, frame);
                }
            }
        }
        for py in y..y + h {
            if py < ph {
                if x < pw {
                    canvas.set_pixel_colored(x, py, frame);
                }
                let right = x + w.saturating_sub(1);
                if right < pw {
                    canvas.set_pixel_colored(right, py, frame);
                }
            }
        }
        // Inner glow
        for py in (y + 1)..(y + h.saturating_sub(1)) {
            for px in (x + 1)..(x + w.saturating_sub(1)) {
                if px < pw && py < ph {
                    canvas.set_pixel_colored(px, py, light);
                }
            }
        }
    }

    fn draw_palms_braille(&self, canvas: &mut BrailleCanvas, brightness: f64) {
        let trunk_color = rgb(120, 80, 40, brightness);
        let leaf1 = rgb(34, 120, 50, brightness);
        let leaf2 = rgb(28, 100, 40, brightness);

        for &(base_x, trunk_h, lean) in &self.palms {
            let by = self.ground_y as f64;

            // Trunk: 3 line segments forming gentle curve
            let p0 = (base_x, by);
            let p1 = (base_x + lean * 0.3, by - trunk_h * 0.33);
            let p2 = (base_x + lean * 0.7, by - trunk_h * 0.66);
            let p3 = (base_x + lean, by - trunk_h);

            canvas.draw_line(p0.0, p0.1, p1.0, p1.1, trunk_color);
            canvas.draw_line(p1.0, p1.1, p2.0, p2.1, trunk_color);
            canvas.draw_line(p2.0, p2.1, p3.0, p3.1, trunk_color);

            // Fronds
            let sway = (self.base.time * 0.6 + lean).sin() * 0.15;
            let leaf_len = trunk_h * 0.45;
            let angles: &[f64] = &[-1.8, -1.2, -0.5, 0.5, 1.2, 1.8];

            for &base_angle in angles {
                let a = base_angle + sway;
                let color = if base_angle.abs() > 1.0 { leaf2 } else { leaf1 };

                // Shoulder: goes up-outward
                let shoulder_dist = leaf_len * 0.4;
                let up_factor = (1.0 - a.abs() / 2.5).max(0.2);
                let sx = p3.0 + a.sin() * shoulder_dist;
                let sy = p3.1 - up_factor * shoulder_dist;

                // Tip: droops outward
                let tip_x = p3.0 + a.sin() * leaf_len;
                let tip_y = p3.1 + a.abs() * leaf_len * 0.12;

                canvas.draw_line(p3.0, p3.1, sx, sy, color);
                canvas.draw_line(sx, sy, tip_x, tip_y, color);
            }
        }
    }

    fn draw_stars_braille(&self, canvas: &mut BrailleCanvas, brightness: f64) {
        for star in &self.stars {
            if star.x < canvas.pixel_width && star.y < canvas.pixel_height {
                let twinkle = (self.base.time * star.speed + star.phase).sin() * 0.5 + 0.5;
                if star.is_constellation {
                    // Constellation stars are brighter and steadier
                    let l = 0.6 + twinkle * 0.3;
                    let fg = hsl_to_rgb(0.14, 0.3, l, brightness);
                    canvas.set_pixel_colored(star.x, star.y, fg);
                } else if twinkle > 0.25 {
                    let l = 0.2 + twinkle * 0.4;
                    let fg = hsl_to_rgb(0.0, 0.0, l, brightness);
                    canvas.set_pixel_colored(star.x, star.y, fg);
                }
            }
        }
    }

    fn draw_shooting_star_braille(&self, canvas: &mut BrailleCanvas, brightness: f64) {
        if let Some(ref ss) = self.shooting_star {
            let progress = (ss.life / ss.max_life).clamp(0.0, 1.0);
            let tail_len: usize = 12;
            for i in 0..tail_len {
                let t = i as f64 / tail_len as f64;
                let px = (ss.x - ss.dx * ss.life * t * 0.05) as usize;
                let py = (ss.y - ss.dy * ss.life * t * 0.05) as usize;
                let fade = (1.0 - t) * (1.0 - progress);
                if px < canvas.pixel_width && py < canvas.pixel_height && fade > 0.05 {
                    let fg = hsl_to_rgb(0.12, 0.2, fade * 0.8, brightness);
                    canvas.set_pixel_colored(px, py, fg);
                }
            }
        }
    }

    fn draw_fireflies_braille(&self, canvas: &mut BrailleCanvas, brightness: f64) {
        // House bounding box — skip fireflies here so window glow stays stable
        // (braille "last color wins" would override the window color)
        let house_top = self.ground_y.saturating_sub(self.house_h + 4);
        let house_left = self.house_x.saturating_sub(2);
        let house_right = self.house_x + self.house_w + self.porch_w + 2;

        for f in &self.fireflies {
            let glow = (self.base.time * f.freq + f.phase).sin() * 0.5 + 0.5;
            if glow > 0.2 {
                let px = f.x as usize;
                let py = f.y as usize;
                let in_house =
                    px >= house_left && px < house_right && py >= house_top && py < self.ground_y;
                if !in_house && px < canvas.pixel_width && py < canvas.pixel_height {
                    let l = glow * 0.55 + 0.1;
                    let fg = hsl_to_rgb(0.15, 0.85, l, brightness);
                    canvas.set_pixel_colored(px, py, fg);
                }
            }
        }
    }

    fn draw_flags_braille(&self, canvas: &mut BrailleCanvas, brightness: f64) {
        let total = self.flags.len();
        if total == 0 {
            return;
        }

        // Scale each flag pixel 2x so stripes are visible
        let fs: usize = if canvas.pixel_width >= 100 { 2 } else { 1 };
        let fw = FLAG_W * fs;
        let fh = FLAG_H * fs;
        let gap = FLAG_GAP * fs;
        let slot_w = fw + gap;
        let total_w = total * slot_w;
        let banner_y = self.ground_y + 2;

        if banner_y + fh > canvas.pixel_height {
            return;
        }

        let scroll = (self.flag_scroll * fs as f64) as usize % total_w;

        for (i, flag) in self.flags.iter().enumerate() {
            let base_x = (i * slot_w) as i32 - scroll as i32;
            for offset in [0i32, total_w as i32] {
                let fx = base_x + offset;
                if fx + fw as i32 <= 0 || fx >= canvas.pixel_width as i32 {
                    continue;
                }
                for (row, flag_row) in flag.iter().enumerate().take(FLAG_H) {
                    for (col, &(r, g, b)) in flag_row.iter().enumerate().take(FLAG_W) {
                        let color = rgb(r, g, b, brightness);
                        for sy in 0..fs {
                            for sx in 0..fs {
                                let px = fx + (col * fs + sx) as i32;
                                let py = banner_y + row * fs + sy;
                                if px >= 0
                                    && (px as usize) < canvas.pixel_width
                                    && py < canvas.pixel_height
                                {
                                    canvas.set_pixel_colored(px as usize, py, color);
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // --- Block / ASCII fallback ----------------------------------------------------

    fn render_block(&self, buffer: &mut FrameBuffer, palette: &Palette, brightness: f64) {
        let bg = palette.bg_color(brightness);
        buffer.clear_back_with_bg(bg);

        let tw = self.base.width;
        let th = self.base.height;

        // Stars
        for star in &self.stars {
            if star.x < tw && star.y < th {
                let twinkle = (self.base.time * star.speed + star.phase).sin() * 0.5 + 0.5;
                if star.is_constellation || twinkle > 0.35 {
                    let ch = if star.is_constellation { '*' } else { '.' };
                    let l = if star.is_constellation {
                        0.7 + twinkle * 0.3
                    } else {
                        0.3 + twinkle * 0.4
                    };
                    let fg = hsl_to_rgb(0.0, 0.0, l, brightness);
                    buffer.set(star.x, star.y, Cell { ch, fg, bg });
                }
            }
        }

        // Ground
        let grass = rgb(25, 65, 25, brightness);
        for y in self.ground_y..th {
            for x in 0..tw {
                buffer.set(
                    x,
                    y,
                    Cell {
                        ch: '\u{2592}',
                        fg: grass,
                        bg,
                    },
                );
            }
        }

        // House
        let wall = rgb(255, 175, 185, brightness);
        let hy = self.ground_y.saturating_sub(self.house_h);
        for y in hy..self.ground_y {
            for x in self.house_x..self.house_x + self.house_w {
                if x < tw && y < th {
                    buffer.set(
                        x,
                        y,
                        Cell {
                            ch: '\u{2588}',
                            fg: wall,
                            bg,
                        },
                    );
                }
            }
        }

        // Fireflies
        for f in &self.fireflies {
            let glow = (self.base.time * f.freq + f.phase).sin() * 0.5 + 0.5;
            let px = f.x as usize;
            let py = f.y as usize;
            if px < tw && py < th && glow > 0.4 {
                let fg = hsl_to_rgb(0.15, 0.8, glow * 0.5, brightness);
                buffer.set(px, py, Cell { ch: '.', fg, bg });
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Scene trait
// ---------------------------------------------------------------------------

impl Scene for CasitaScene {
    fn name(&self) -> &str {
        "casita"
    }

    fn description(&self) -> &str {
        "Tropical night with pink casita, palm trees, fireflies & DtMF stars"
    }

    fn init(&mut self, width: usize, height: usize, mode: RenderMode) {
        self.base.init(width, height, mode);
        self.compute_layout();
        self.generate_stars();
        self.generate_fireflies();
        self.shooting_star = None;
        self.next_shooting = 3.0;
        self.flag_scroll = 0.0;
    }

    fn update(&mut self, dt: f64, _palette: &Palette, _brightness: f64) {
        self.base.time += dt;

        // Firefly drift
        let pw = self.base.pixel_width as f64;
        let ph = self.base.pixel_height as f64;
        for f in &mut self.fireflies {
            f.x += f.vx * dt + (self.base.time * 0.5 + f.phase).sin() * 0.4 * dt;
            f.y += f.vy * dt + (self.base.time * 0.3 + f.phase * 1.5).cos() * 0.3 * dt;
            if f.x < 0.0 {
                f.x += pw;
            }
            if f.x >= pw {
                f.x -= pw;
            }
            if f.y < ph * 0.3 {
                f.vy = f.vy.abs();
            }
            if f.y >= ph * 0.92 {
                f.vy = -f.vy.abs();
            }
        }

        // Shooting star
        if let Some(ref mut ss) = self.shooting_star {
            ss.life += dt;
            ss.x += ss.dx * dt;
            ss.y += ss.dy * dt;
            if ss.life >= ss.max_life {
                self.shooting_star = None;
            }
        }

        self.next_shooting -= dt;
        if self.next_shooting <= 0.0 && self.shooting_star.is_none() {
            let mut rng = rand::thread_rng();
            let sky_h = self.base.pixel_height as f64 * 0.4;
            self.shooting_star = Some(ShootingStar {
                x: rng.gen_range(pw * 0.1..pw * 0.9),
                y: rng.gen_range(5.0..sky_h),
                dx: rng.gen_range(80.0..160.0) * if rng.gen() { 1.0 } else { -1.0 },
                dy: rng.gen_range(20.0..60.0),
                life: 0.0,
                max_life: rng.gen_range(0.3..0.6),
            });
            self.next_shooting = rng.gen_range(5.0..12.0);
        }

        // Flag scroll
        let total_w = self.flags.len() * (FLAG_W + FLAG_GAP);
        self.flag_scroll += FLAG_SCROLL_SPEED * dt;
        if total_w > 0 && self.flag_scroll >= total_w as f64 {
            self.flag_scroll -= total_w as f64;
        }
    }

    fn render(&self, buffer: &mut FrameBuffer, palette: &Palette, brightness: f64) {
        let bg = palette.bg_color(brightness);

        match self.base.mode {
            RenderMode::Braille => {
                let mut canvas = BrailleCanvas::new(self.base.width, self.base.height);
                canvas.set_bg(bg);

                // Back to front
                self.draw_stars_braille(&mut canvas, brightness);
                self.draw_shooting_star_braille(&mut canvas, brightness);
                self.draw_ground_braille(&mut canvas, brightness);
                self.draw_palms_braille(&mut canvas, brightness);
                self.draw_house_braille(&mut canvas, brightness);
                self.draw_flags_braille(&mut canvas, brightness);
                self.draw_fireflies_braille(&mut canvas, brightness);

                canvas.blit(buffer);
            }
            _ => {
                self.render_block(buffer, palette, brightness);
            }
        }
    }

    fn resize(&mut self, width: usize, height: usize) {
        self.init(width, height, self.base.mode);
    }
}

inventory::submit! {
    crate::scene::SceneEntry { factory: || Box::new(CasitaScene::new()) }
}
