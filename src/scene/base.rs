use crate::scene::RenderMode;

/// Shared base fields for scenes that use the standard terminal + pixel coordinate system.
///
/// Handles the common pattern of tracking terminal dimensions and computing pixel
/// dimensions based on render mode (Braille = 2x width, 4x height).
pub struct SceneBase {
    pub time: f64,
    pub mode: RenderMode,
    pub width: usize,
    pub height: usize,
    pub pixel_width: usize,
    pub pixel_height: usize,
}

impl SceneBase {
    pub fn new() -> Self {
        Self {
            time: 0.0,
            mode: RenderMode::Braille,
            width: 80,
            height: 24,
            pixel_width: 160,
            pixel_height: 96,
        }
    }

    /// Initialize dimensions. Computes pixel dimensions from terminal size and render mode.
    pub fn init(&mut self, width: usize, height: usize, mode: RenderMode) {
        self.width = width;
        self.height = height;
        self.mode = mode;
        self.time = 0.0;

        if mode == RenderMode::Braille {
            self.pixel_width = width * 2;
            self.pixel_height = height * 4;
        } else {
            self.pixel_width = width;
            self.pixel_height = height;
        }
    }

    /// Returns the center of the pixel coordinate space.
    pub fn center(&self) -> (f64, f64) {
        (
            self.pixel_width as f64 / 2.0,
            self.pixel_height as f64 / 2.0,
        )
    }
}

impl Default for SceneBase {
    fn default() -> Self {
        Self::new()
    }
}
