use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

use crate::app::{App, Mode};
use crate::format::{format_duration, format_lap_delta};

pub fn render(f: &mut Frame, app: &App) {
    let area = f.area();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(5),  // big number
            Constraint::Length(3),  // hint line
            Constraint::Min(0),     // laps fill the rest
        ])
        .split(area);

    render_clock(f, chunks[0], app);
    render_hint(f, chunks[1], app);
    render_laps(f, chunks[2], app);
}

fn render_clock(f: &mut Frame, area: Rect, app: &App) {
    let text = match app.mode {
        Mode::Stopwatch => format_duration(app.elapsed()),
        Mode::Countdown { .. } => match app.countdown_remaining() {
            Some(r) if !r.is_zero() => format_duration(r),
            _ => "00:00:00.00".to_string(),
        },
    };
    let color = if app.running { Color::Green } else { Color::Yellow };
    let p = Paragraph::new(Line::from(Span::styled(
        text,
        Style::default().fg(color).add_modifier(Modifier::BOLD),
    )))
    .alignment(Alignment::Center)
    .block(Block::default().borders(Borders::ALL));
    f.render_widget(p, area);
}

fn render_hint(f: &mut Frame, area: Rect, _app: &App) {
    let hint = "ENTER: lap   SPACE: pause   r: reset   q: quit";
    let p = Paragraph::new(hint)
        .alignment(Alignment::Center)
        .style(Style::default().fg(Color::Gray));
    f.render_widget(p, area);
}

fn render_laps(f: &mut Frame, area: Rect, app: &App) {
    let lines: Vec<Line> = app
        .laps
        .iter()
        .enumerate()
        .map(|(i, &t)| {
            let delta = if i == 0 {
                String::new()
            } else {
                format_lap_delta(t, app.laps[i - 1])
            };
            Line::from(format!("  {:2}. {}{}", i + 1, format_duration(t), delta))
        })
        .collect();

    let title = if lines.is_empty() {
        "Laps (none yet)".to_string()
    } else {
        format!("Laps ({})", lines.len())
    };

    let p = Paragraph::new(lines).block(Block::default().borders(Borders::ALL).title(title));
    f.render_widget(p, area);
}
