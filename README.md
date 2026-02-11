# Harmonics

Terminal visualizations for ambient backgrounds. Renders mathematical and generative art using braille characters, block elements, or ASCII with palette-based coloring.

```
harmonics
```

## Install

```bash
curl -fsSL https://raw.githubusercontent.com/MartinEliasQ/harmonics/main/install.sh | sh
```

Or with Cargo:

```bash
cargo install harmonics
```

Or build from source:

```bash
git clone https://github.com/MartinEliasQ/harmonics.git
cd harmonics
cargo build --release
./target/release/harmonics
```

## Usage

```bash
harmonics                          # cycle through all scenes
harmonics -s waves                 # run a specific scene
harmonics -s casita -c ember       # scene + palette
harmonics --list                   # list scenes, palettes, overlays
harmonics --poems                  # enable poem subtitles
harmonics --focus 25               # 25-minute focus timer
harmonics --circadian              # palette follows time of day
harmonics -c ocean -b 80 -f 20    # ocean palette, 80% brightness, 20fps
harmonics --ascii                  # ASCII-only mode (no braille)
harmonics -r -d 60 -t dissolve    # random order, 60s per scene, dissolve transition
```

## Scenes

16 scenes, each auto-cycling by default:

| Scene | Description |
|-------|-------------|
| `attractor` | Clifford strange attractor morphing patterns |
| `boids` | Flocking simulation (separation, alignment, cohesion) |
| `casita` | Tropical night with pink casita, palm trees, fireflies & DtMF stars |
| `fireworks` | Fireworks display over pixel-art skyline |
| `lissajous` | Lissajous curves / harmonograph |
| `lsystem` | L-system fractal tree growth |
| `mandelbrot` | Mandelbrot/Julia set fractal zoom |
| `perlin` | Perlin noise flow fields with drifting particles |
| `physarum` | Slime mold transport network simulation |
| `reaction` | Gray-Scott reaction-diffusion (organic patterns) |
| `sandpile` | Abelian sandpile (fractal avalanche patterns) |
| `sauron` | Eye of Sauron (fiery eye with scanning pupil and flames) |
| `smoothlife` | Continuous Game of Life (fluid cellular automata) |
| `supernova` | Supernova to black hole (accretion disk collapse) |
| `voronoi` | Animated Voronoi diagram (stained glass cells) |
| `waves` | Wave interference patterns |

## Palettes

Five built-in palettes: **sage** (default), **ocean**, **earth**, **lavender**, **ember**.

Use `--circadian` to auto-select based on time of day:

| Time | Palette |
|------|---------|
| 5 - 7 AM | ember |
| 8 - 11 AM | sage |
| 12 - 4 PM | ocean |
| 5 - 7 PM | earth |
| 8 PM - 4 AM | lavender |

## Keybindings

| Key | Action |
|-----|--------|
| `q` / `Esc` | Quit |
| `Space` | Pause / resume |
| `n` | Next scene |
| `c` | Cycle palette |
| `b` | Toggle breathing exercise |
| `+` / `-` | Adjust speed |
| `]` / `[` | Adjust brightness |

## Overlays

**Poems** (`--poems`) — contemplative poem subtitles that fade in and out over the scene. Includes curated Spanish stanzas; load your own with `--poem-file poems.json`.

**Focus timer** (`--focus N`) — countdown timer in the corner. Rings the terminal bell when complete.

**Breathing** (`b` key) — 4-7-8 breathing guide (inhale 4s, hold 7s, exhale 8s) with an animated circle.

**Circadian** (`--circadian`) — palette shifts automatically with the time of day.

## Rendering

Three modes, selected automatically or forced via flags:

- **Braille** (default) — 2x4 sub-pixel resolution per character cell using Unicode braille
- **Block** (`--braille` disabled) — shade characters (░▒▓█)
- **ASCII** (`--ascii`) — pure text fallback

## CLI Reference

| Flag | Default | Description |
|------|---------|-------------|
| `-s, --scene` | all | Scene name |
| `-c, --color` | sage | Palette name |
| `-b, --brightness` | 70 | Brightness (0-100) |
| `-S, --speed` | 1.0 | Speed multiplier (0.1-2.0) |
| `-f, --fps` | 15 | Frame rate (5-30) |
| `-d, --duration` | 300 | Seconds per scene |
| `-t, --transition` | crossfade | Transition: crossfade, dissolve, none |
| `-r, --random` | off | Randomize scene order |
| `-l, --list` | | List all scenes and exit |
| `--braille` | | Force braille mode |
| `--ascii` | | Force ASCII mode |
| `--poems` | | Enable poem overlay |
| `--poem-file` | | Custom poem JSON (implies --poems) |
| `--focus N` | | Focus timer (minutes) |
| `--circadian` | | Auto-select palette by time of day |

## Adding a Scene

Two files, zero wiring:

1. Create `src/scene/yourscene.rs` — implement the `Scene` trait
2. Add `pub mod yourscene;` to `src/scene/mod.rs`
3. Add `inventory::submit!` at the bottom of your file

The scene is automatically discovered, tested, and available via `--scene yourscene`. See [CONTRIBUTING.md](CONTRIBUTING.md) for the full template and guidelines.

## Architecture

```
src/
  main.rs           Event loop, overlay rendering
  cli.rs            Clap argument definitions
  terminal.rs       Terminal setup/teardown
  scene/
    mod.rs          Scene trait, SceneManager, auto-registration
    base.rs         SceneBase (shared dimensions, time)
    *.rs            One file per scene
  color/
    palettes.rs     5 palettes + circadian selection
    utils.rs        rgb(), hsl_to_rgb(), lerp_color()
  overlay/
    breathing.rs    4-7-8 breathing guide
    focus.rs        Pomodoro timer
    poem.rs         Poem subtitle overlay
    poems.json      Curated Spanish stanzas
  renderer/
    buffer.rs       Double-buffered FrameBuffer with diff
    braille.rs      BrailleCanvas (2x4 sub-pixel drawing)
    block.rs        BlockCanvas (shade characters)
    ascii.rs        AsciiCanvas (density ramp)
    output.rs       Terminal output with diff rendering
  math/             Interpolation, Vec2, L-system grammar
```

## License

MIT
