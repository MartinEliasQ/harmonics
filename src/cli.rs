use clap::Parser;

#[derive(Parser, Debug)]
#[command(name = "harmonic", about = "Terminal mathematical visualizations")]
pub struct Args {
    /// Scene to display (use --list to see all)
    #[arg(short = 's', long)]
    pub scene: Option<String>,

    /// Color palette: sage, ocean, earth, lavender, ember
    #[arg(short = 'c', long, default_value = "sage")]
    pub color: String,

    /// Animation speed multiplier (0.1-2.0)
    #[arg(short = 'S', long, default_value_t = 1.0)]
    pub speed: f64,

    /// Frame rate (5-30)
    #[arg(short = 'f', long, default_value_t = 15)]
    pub fps: u32,

    /// Transition type: crossfade, dissolve, none
    #[arg(short = 't', long, default_value = "crossfade")]
    pub transition: String,

    /// Scene duration in seconds before transition
    #[arg(short = 'd', long, default_value_t = 300)]
    pub duration: u64,

    /// Random scene order
    #[arg(short = 'r', long)]
    pub random: bool,

    /// Brightness (0-100)
    #[arg(short = 'b', long, default_value_t = 70)]
    pub brightness: u32,

    /// List available scenes
    #[arg(short = 'l', long)]
    pub list: bool,

    /// Force Braille rendering mode
    #[arg(long)]
    pub braille: bool,

    /// Force ASCII-only mode
    #[arg(long)]
    pub ascii: bool,

    /// Enable contemplative poem overlay (Kill Bill style subtitles)
    #[arg(long)]
    pub poems: bool,

    /// Custom poem collection JSON file (implies --poems)
    #[arg(long, value_name = "FILE")]
    pub poem_file: Option<String>,

    /// Focus timer in minutes (shows countdown, rings bell on completion)
    #[arg(long, value_name = "MINUTES")]
    pub focus: Option<u32>,

    /// Auto-select palette based on time of day
    #[arg(long)]
    pub circadian: bool,
}
