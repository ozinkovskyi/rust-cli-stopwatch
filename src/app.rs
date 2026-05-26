use std::io;
use std::time::{Duration, Instant};

use anyhow::Result;
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
    ExecutableCommand,
};
use ratatui::{backend::CrosstermBackend, Terminal};

use crate::ui;

const TICK: Duration = Duration::from_millis(50);

#[derive(Clone, Copy)]
pub enum Mode {
    Stopwatch,
    Countdown { total_seconds: u64 },
}

pub struct App {
    pub mode: Mode,
    pub running: bool,
    started_at: Instant,
    accumulated: Duration,
    pub laps: Vec<Duration>,
}

impl App {
    pub fn new(mode: Mode, start_paused: bool) -> Self {
        Self {
            mode,
            running: !start_paused,
            started_at: Instant::now(),
            accumulated: Duration::ZERO,
            laps: Vec::new(),
        }
    }

    pub fn elapsed(&self) -> Duration {
        if self.running {
            self.accumulated + self.started_at.elapsed()
        } else {
            self.accumulated
        }
    }

    /// Returns Some(remaining) for countdown, None when expired.
    pub fn countdown_remaining(&self) -> Option<Duration> {
        match self.mode {
            Mode::Stopwatch => None,
            Mode::Countdown { total_seconds } => {
                let total = Duration::from_secs(total_seconds);
                Some(total.saturating_sub(self.elapsed()))
            }
        }
    }

    fn toggle_pause(&mut self) {
        if self.running {
            self.accumulated += self.started_at.elapsed();
            self.running = false;
        } else {
            self.started_at = Instant::now();
            self.running = true;
        }
    }

    fn record_lap(&mut self) {
        self.laps.push(self.elapsed());
    }

    fn reset(&mut self) {
        self.accumulated = Duration::ZERO;
        self.started_at = Instant::now();
        self.laps.clear();
    }

    pub fn run(&mut self) -> Result<()> {
        enable_raw_mode()?;
        let mut stdout = io::stdout();
        stdout.execute(EnterAlternateScreen)?;
        let mut terminal = Terminal::new(CrosstermBackend::new(stdout))?;

        let result = self.main_loop(&mut terminal);

        // Restore terminal even if main_loop errored.
        disable_raw_mode()?;
        terminal.backend_mut().execute(LeaveAlternateScreen)?;

        result
    }

    fn main_loop<B: ratatui::backend::Backend>(
        &mut self,
        terminal: &mut Terminal<B>,
    ) -> Result<()> {
        loop {
            terminal.draw(|f| ui::render(f, self))?;

            if event::poll(TICK)? {
                if let Event::Key(key) = event::read()? {
                    if key.kind != KeyEventKind::Press {
                        continue;
                    }
                    match key.code {
                        KeyCode::Char('q') => break,
                        KeyCode::Char(' ') => self.toggle_pause(),
                        KeyCode::Enter => self.record_lap(),
                        KeyCode::Char('r') => self.reset(),
                        _ => {}
                    }
                }
            }
        }
        Ok(())
    }
}
