# Harmonics

Terminal visualizations for ambient backgrounds. Renders mathematical and generative art using braille characters, block elements, or ASCII with palette-based coloring.

## Quick Reference

```bash
cargo build --release          # build
cargo test                     # run all tests (scene auto-discovery, panics, unique names)
cargo clippy -- -D warnings    # lint (must pass clean)
cargo fmt --check              # formatting check
cargo run --release -- -s waves  # preview a specific scene
```

## Architecture

```
src/
  main.rs           Event loop, input handling, overlay rendering
  cli.rs            Clap argument definitions
  terminal.rs       Raw mode setup/teardown
  scene/
    mod.rs          Scene trait + SceneManager + inventory auto-registration
    base.rs         SceneBase (shared dimensions, time, pixel coords)
    *.rs            One file per scene (16 scenes)
  color/
    palettes.rs     5 palettes + circadian selection
    utils.rs        rgb(), hsl_to_rgb(), lerp_color()
  overlay/
    breathing.rs    4-7-8 breathing guide
    focus.rs        Focus timer
    poem.rs         Poem subtitle overlay
    poems.json      Curated stanzas
  renderer/
    buffer.rs       Double-buffered FrameBuffer with diff
    braille.rs      BrailleCanvas (2x4 sub-pixel drawing)
    block.rs        BlockCanvas (shade characters)
    ascii.rs        AsciiCanvas (density ramp)
    output.rs       Terminal output with diff rendering
  math/             Interpolation, Vec2, L-system grammar
```

## Key Patterns

**Scene registration** uses the `inventory` crate for zero-config discovery. Each scene file ends with:
```rust
inventory::submit! {
    crate::scene::SceneEntry { factory: || Box::new(MyScene::new()) }
}
```
No manual wiring in mod.rs beyond `pub mod myname;`. Tests automatically verify all registered scenes.

**Coordinate system**: Braille mode gives 2x4 sub-pixel resolution per terminal cell. Use `SceneBase` which provides `pixel_width` and `pixel_height` already scaled for the active render mode.

**Colors**: Always use `palette.sample(t, brightness)` with `t` in `0.0..1.0` instead of hardcoding colors, so scenes work across all palettes. Exception: scenes with specific aesthetics (like casita) may use hardcoded RGB for fixed elements while still using palette for sky/background.

**Rendering**: Scenes must support Braille, Block, and ASCII modes. Match on `self.base.mode` in `render()`. Use `BrailleCanvas` for pixel-level drawing, `buffer.set()` for character-level.

## Adding a Scene

Two files, zero wiring. See [CONTRIBUTING.md](CONTRIBUTING.md) for the full template.

1. Create `src/scene/yourscene.rs` implementing the `Scene` trait
2. Add `pub mod yourscene;` to `src/scene/mod.rs`
3. Add `inventory::submit!` at the bottom of your file

## Conventions

- Scenes should be **ambient** -- slow, evolving, pleasant for background viewing
- Keep scenes self-contained in a single file
- Scene names are lowercase and short (used as `--scene` flag values)
- No new dependencies without discussion
