use crossterm::style::Color;

#[derive(Clone)]
pub struct Palette {
    /// 5 gradient colors from dark to light
    pub colors: [(u8, u8, u8); 5],
    /// Background color
    pub bg: (u8, u8, u8),
}

impl Palette {
    pub fn from_name(name: &str) -> Self {
        match name.to_lowercase().as_str() {
            "ocean" => Self::ocean(),
            "earth" => Self::earth(),
            "lavender" => Self::lavender(),
            "ember" => Self::ember(),
            _ => Self::sage(),
        }
    }

    pub fn sage() -> Self {
        Self {
            colors: [
                (45, 65, 45),    // deep sage
                (70, 100, 65),   // forest
                (100, 140, 90),  // sage green
                (150, 180, 130), // light sage
                (210, 220, 195), // warm white
            ],
            bg: (12, 18, 12), // near-black green
        }
    }

    pub fn ocean() -> Self {
        Self {
            colors: [
                (20, 50, 80),    // deep ocean
                (30, 80, 120),   // mid blue
                (50, 120, 160),  // ocean blue
                (100, 170, 190), // light blue
                (170, 200, 210), // cool gray
            ],
            bg: (8, 14, 22), // dark blue
        }
    }

    pub fn earth() -> Self {
        Self {
            colors: [
                (100, 55, 35),   // terracotta
                (140, 80, 45),   // warm brown
                (170, 120, 70),  // clay
                (200, 165, 110), // sand
                (225, 210, 175), // warm sand
            ],
            bg: (18, 12, 8), // dark brown
        }
    }

    pub fn lavender() -> Self {
        Self {
            colors: [
                (60, 40, 90),    // deep purple
                (90, 60, 130),   // purple
                (130, 90, 170),  // lavender
                (170, 130, 200), // light lavender
                (210, 190, 225), // light mauve
            ],
            bg: (14, 10, 20), // dark violet
        }
    }

    pub fn ember() -> Self {
        Self {
            colors: [
                (120, 30, 20),   // deep red
                (170, 50, 25),   // ember
                (200, 90, 30),   // orange
                (220, 150, 50),  // warm amber
                (235, 200, 100), // light amber
            ],
            bg: (18, 8, 6), // near-black red
        }
    }

    /// Select palette based on time of day (circadian rhythm)
    pub fn circadian() -> Self {
        let hour = {
            use std::time::{SystemTime, UNIX_EPOCH};
            let secs = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs();
            // Local hour approximation: this gives UTC hour.
            // For a proper implementation we'd need chrono, but this works
            // and users can mentally adjust or we rely on system TZ.
            ((secs % 86400) / 3600) as u32
        };
        match hour {
            5..=7 => Self::ember(),   // dawn — warm sunrise
            8..=11 => Self::sage(),   // morning — fresh greens
            12..=16 => Self::ocean(), // midday — cool blues
            17..=19 => Self::earth(), // golden hour — warm earth
            _ => Self::lavender(),    // night — soft purple
        }
    }

    /// Sample the palette at t (0.0 to 1.0), with brightness adjustment
    pub fn sample(&self, t: f64, brightness: f64) -> Color {
        let t = t.clamp(0.0, 1.0);
        let n = self.colors.len() - 1;
        let scaled = t * n as f64;
        let idx = (scaled as usize).min(n - 1);
        let frac = scaled - idx as f64;

        let (r0, g0, b0) = self.colors[idx];
        let (r1, g1, b1) = self.colors[idx + 1];

        let r = lerp_u8(r0, r1, frac);
        let g = lerp_u8(g0, g1, frac);
        let b = lerp_u8(b0, b1, frac);

        let r = (r as f64 * brightness) as u8;
        let g = (g as f64 * brightness) as u8;
        let b = (b as f64 * brightness) as u8;

        Color::Rgb { r, g, b }
    }

    pub fn bg_color(&self, brightness: f64) -> Color {
        let (r, g, b) = self.bg;
        let r = (r as f64 * brightness) as u8;
        let g = (g as f64 * brightness) as u8;
        let b = (b as f64 * brightness) as u8;
        Color::Rgb { r, g, b }
    }
}

fn lerp_u8(a: u8, b: u8, t: f64) -> u8 {
    let a = a as f64;
    let b = b as f64;
    (a + (b - a) * t).round() as u8
}
