use crossterm::style::Color;

/// Create an RGB color scaled by brightness.
pub fn rgb(r: u8, g: u8, b: u8, brightness: f64) -> Color {
    Color::Rgb {
        r: (r as f64 * brightness).min(255.0) as u8,
        g: (g as f64 * brightness).min(255.0) as u8,
        b: (b as f64 * brightness).min(255.0) as u8,
    }
}

/// Linearly interpolate between two RGB colors, scaled by brightness.
pub fn lerp_color(c1: (u8, u8, u8), c2: (u8, u8, u8), t: f64, brightness: f64) -> Color {
    let t = t.clamp(0.0, 1.0);
    let r = (c1.0 as f64 + (c2.0 as f64 - c1.0 as f64) * t) * brightness;
    let g = (c1.1 as f64 + (c2.1 as f64 - c1.1 as f64) * t) * brightness;
    let b = (c1.2 as f64 + (c2.2 as f64 - c1.2 as f64) * t) * brightness;
    Color::Rgb {
        r: r.clamp(0.0, 255.0) as u8,
        g: g.clamp(0.0, 255.0) as u8,
        b: b.clamp(0.0, 255.0) as u8,
    }
}

/// Convert HSL (h: 0-1, s: 0-1, l: 0-1) to an RGB Color with brightness scaling.
pub fn hsl_to_rgb(h: f64, s: f64, l: f64, brightness: f64) -> Color {
    let h = h.fract().abs();
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((h * 6.0) % 2.0 - 1.0).abs());
    let m = l - c / 2.0;
    let (r1, g1, b1) = match (h * 6.0) as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let r = ((r1 + m) * 255.0 * brightness).round().clamp(0.0, 255.0) as u8;
    let g = ((g1 + m) * 255.0 * brightness).round().clamp(0.0, 255.0) as u8;
    let b = ((b1 + m) * 255.0 * brightness).round().clamp(0.0, 255.0) as u8;
    Color::Rgb { r, g, b }
}
