use anyhow::Result;
use clap::Parser;

mod app;
mod ui;
mod format;

use app::{App, Mode};

#[derive(Parser)]
#[command(name = "stopwatch", version, about = "Terminal stopwatch with laps")]
struct Cli {
    /// Start paused (useful for "ready, set, go").
    #[arg(long)]
    paused: bool,

    /// Countdown from N seconds instead of counting up.
    #[arg(long, value_name = "SECONDS")]
    countdown: Option<u64>,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    let mode = if let Some(secs) = cli.countdown {
        Mode::Countdown { total_seconds: secs }
    } else {
        Mode::Stopwatch
    };

    let mut app = App::new(mode, cli.paused);
    app.run()
}
