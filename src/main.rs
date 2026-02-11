mod cli;
mod color;
mod math;
mod overlay;
mod renderer;
mod scene;
mod terminal;

use clap::Parser;
use cli::Args;
use color::palettes::Palette;
use overlay::breathing::BreathingOverlay;
use overlay::focus::FocusOverlay;
use overlay::poem::PoemOverlay;
use renderer::buffer::FrameBuffer;
use scene::{RenderMode, SceneManager};
use terminal::Terminal;

use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use std::io::{self, stdout, Write};
use std::time::{Duration, Instant};

fn main() -> io::Result<()> {
    let args = Args::parse();

    if args.list {
        println!("Available scenes:");
        let scenes = scene::create_all_scenes();
        for s in &scenes {
            println!("  {:<13} - {}", s.name(), s.description());
        }
        println!("\nAvailable palettes:");
        println!("  sage, ocean, earth, lavender, ember");
        println!("\nOverlays:");
        println!("  --poems       Contemplative poem subtitles (Kill Bill style)");
        println!("  --focus N     Focus timer (minutes), rings bell on completion");
        println!("  --circadian   Auto-select palette by time of day");
        println!("  b key         Toggle breathing exercise guide");
        return Ok(());
    }

    let term = Terminal::new()?;
    run(term, args)
}

fn run(mut term: Terminal, args: Args) -> io::Result<()> {
    let palette = if args.circadian {
        Palette::circadian()
    } else {
        Palette::from_name(&args.color)
    };
    let brightness = (args.brightness.min(100) as f64) / 100.0;
    let speed = args.speed.clamp(0.1, 2.0);
    let frame_duration = Duration::from_secs_f64(1.0 / args.fps.clamp(5, 30) as f64);

    let render_mode = if args.ascii {
        RenderMode::Ascii
    } else {
        RenderMode::Braille
    };

    let mut buffer = FrameBuffer::new(term.width as usize, term.height as usize);
    let mut scene_manager = SceneManager::new(
        term.width as usize,
        term.height as usize,
        args.scene.as_deref(),
        args.random,
        args.duration,
        &args.transition,
        render_mode,
    );

    // Poem overlay
    let mut poem_overlay = if args.poem_file.is_some() || args.poems {
        Some(if let Some(ref path) = args.poem_file {
            PoemOverlay::from_file(path)
        } else {
            PoemOverlay::new()
        })
    } else {
        None
    };

    // Focus timer overlay
    let mut focus_overlay = args.focus.map(FocusOverlay::new);

    // Breathing overlay (toggled with 'b' key)
    let mut breathing_overlay = BreathingOverlay::new();

    let mut paused = false;
    let mut last_frame = Instant::now();
    let mut stdout = stdout();

    loop {
        let frame_start = Instant::now();

        // Poll input
        let timeout = Duration::from_millis(1);
        if let Some(event) = term.poll_event(timeout)? {
            match event {
                Event::Key(KeyEvent {
                    code: KeyCode::Char('q'),
                    ..
                })
                | Event::Key(KeyEvent {
                    code: KeyCode::Esc, ..
                }) => break,
                Event::Key(KeyEvent {
                    code: KeyCode::Char('c'),
                    modifiers: KeyModifiers::CONTROL,
                    ..
                }) => break,
                Event::Key(KeyEvent {
                    code: KeyCode::Char(' '),
                    ..
                }) => {
                    paused = !paused;
                }
                Event::Key(KeyEvent {
                    code: KeyCode::Char('n'),
                    ..
                }) => {
                    scene_manager.next_scene(term.width as usize, term.height as usize);
                }
                Event::Key(KeyEvent {
                    code: KeyCode::Char('c'),
                    ..
                }) => {
                    scene_manager.cycle_palette();
                }
                Event::Key(KeyEvent {
                    code: KeyCode::Char('b'),
                    ..
                }) => {
                    breathing_overlay.toggle();
                }
                Event::Key(KeyEvent {
                    code: KeyCode::Char('+'),
                    ..
                })
                | Event::Key(KeyEvent {
                    code: KeyCode::Char('='),
                    ..
                }) => {
                    scene_manager.adjust_speed(0.1);
                }
                Event::Key(KeyEvent {
                    code: KeyCode::Char('-'),
                    ..
                }) => {
                    scene_manager.adjust_speed(-0.1);
                }
                Event::Key(KeyEvent {
                    code: KeyCode::Char(']'),
                    ..
                }) => {
                    scene_manager.adjust_brightness(0.05);
                }
                Event::Key(KeyEvent {
                    code: KeyCode::Char('['),
                    ..
                }) => {
                    scene_manager.adjust_brightness(-0.05);
                }
                Event::Resize(w, h) => {
                    term.width = w;
                    term.height = h;
                    buffer = FrameBuffer::new(w as usize, h as usize);
                    scene_manager.resize(w as usize, h as usize);
                    term.clear()?;
                }
                _ => {}
            }
        }

        if !paused {
            let now = Instant::now();
            let dt = now.duration_since(last_frame).as_secs_f64().min(0.1) * speed;
            last_frame = now;

            scene_manager.update(dt, &palette, brightness);
            scene_manager.render(&mut buffer, &palette, brightness);

            // Overlays (render on top of scene)
            if let Some(ref mut poems) = poem_overlay {
                poems.update(dt);
                poems.render(&mut buffer);
            }

            if let Some(ref mut focus) = focus_overlay {
                focus.update(dt);
                if focus.is_active() {
                    focus.render(&mut buffer);
                }
                if focus.bell_pending() {
                    // Ring terminal bell
                    write!(stdout, "\x07")?;
                }
            }

            if breathing_overlay.is_active() {
                breathing_overlay.update(dt);
                breathing_overlay.render(&mut buffer);
            }
        } else {
            last_frame = Instant::now();
        }

        renderer::output::flush_diff(&mut buffer, &mut stdout)?;
        stdout.flush()?;
        buffer.swap();

        let elapsed = frame_start.elapsed();
        if elapsed < frame_duration {
            std::thread::sleep(frame_duration - elapsed);
        }
    }

    Ok(())
}
