# Contributing to Harmonics

Adding a new scene requires **2 files touched**: your scene file and one line in `mod.rs`.

## Quick Start

### 1. Create your scene file

Copy this template to `src/scene/yourscene.rs`:

```rust
use crate::color::palettes::Palette;
use crate::renderer::braille::BrailleCanvas;
use crate::renderer::buffer::FrameBuffer;
use crate::scene::base::SceneBase;
use crate::scene::{RenderMode, Scene};

pub struct YourScene {
    base: SceneBase,
    // Add your scene-specific state here
}

impl YourScene {
    pub fn new() -> Self {
        Self {
            base: SceneBase::new(),
        }
    }
}

impl Scene for YourScene {
    fn name(&self) -> &str {
        "yourscene"  // Lowercase, used in --scene flag
    }

    fn description(&self) -> &str {
        "Short description for --list output"
    }

    fn init(&mut self, width: usize, height: usize, mode: RenderMode) {
        self.base.init(width, height, mode);
        // Initialize your scene state here.
        // self.base.pixel_width and self.base.pixel_height are set by init().
        // Braille mode: pixel_width = width * 2, pixel_height = height * 4
        // Block mode:   pixel_width = width,     pixel_height = height * 2
        // ASCII mode:   pixel_width = width,     pixel_height = height
    }

    fn update(&mut self, dt: f64, _palette: &Palette, _brightness: f64) {
        self.base.time += dt;
        // Update your simulation. dt is seconds since last frame.
    }

    fn render(&self, buffer: &mut FrameBuffer, palette: &Palette, brightness: f64) {
        let bg = palette.bg_color(brightness);

        match self.base.mode {
            RenderMode::Braille => {
                let mut canvas = BrailleCanvas::new(self.base.width, self.base.height);
                canvas.set_bg(bg);

                // Draw pixels using canvas.set_pixel_colored(px, py, color)
                // or canvas.draw_line(x0, y0, x1, y1, color)
                // Use palette.sample(t, brightness) for colors where t is 0.0..1.0

                canvas.blit(buffer);
            }
            _ => {
                // Block/ASCII fallback
                buffer.clear_back_with_bg(bg);
                // Use buffer.set(x, y, Cell { ch, fg, bg }) for character output
            }
        }
    }

    fn resize(&mut self, width: usize, height: usize) {
        self.base.width = width;
        self.base.height = height;
    }
}

// This line auto-registers your scene -- no other wiring needed
inventory::submit! {
    crate::scene::SceneEntry { factory: || Box::new(YourScene::new()) }
}
```

### 2. Register the module

Add one line to `src/scene/mod.rs`:

```rust
pub mod yourscene;
```

### 3. Build and test

```bash
# Preview your scene
cargo run --release -- -s yourscene

# Run auto-tests (checks all scenes for panics, unique names, descriptions)
cargo test

# Check formatting and lints
cargo fmt --check
cargo clippy -- -D warnings
```

## Guidelines

- **Scenes should be ambient** -- slow, evolving, pleasant to watch in the background.
- **Use the palette system** -- call `palette.sample(t, brightness)` with `t` in `0.0..1.0` instead of hardcoding colors. This ensures your scene works with all 5 palettes.
- **Support all render modes** -- Braille gives 2x4 sub-cell resolution, Block gives shade characters, ASCII is the lowest fidelity fallback.
- **Use `SceneBase`** for common fields (time, dimensions, mode) to avoid boilerplate.
- **Color utilities** are available in `crate::color::utils` -- `rgb()`, `lerp_color()`, `hsl_to_rgb()`.
- **Math utilities** are in `crate::math` -- interpolation functions, Vec2, L-system grammar.
- Keep scenes self-contained in a single file when possible.

## Code Style

- `cargo fmt` with the project's `rustfmt.toml`
- `cargo clippy -- -D warnings` must pass
- Scene names are lowercase, short, and descriptive
- No external dependencies beyond what's in `Cargo.toml` without discussion
