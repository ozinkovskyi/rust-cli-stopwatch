# Architecture

3 files, ~250 lines of Rust. Smallest interesting program I could find.

## Modules

```
main.rs    — CLI parsing, dispatch
app.rs     — state + event loop (the "brain")
ui.rs      — ratatui rendering (the "view")
format.rs  — duration formatting (pure, testable)
```

This split mirrors the standard ratatui pattern. `app.rs` owns mutable state; `ui.rs` reads it via `&App` and renders. No mutation in the UI module.

## Event loop

```
loop {
    draw frame using current state
    poll for keyboard event (50ms timeout)
    if event: update state
    else: re-render (so the clock keeps ticking)
}
```

50ms tick = ~20 fps. Smooth enough for a stopwatch. Higher fps would just waste battery.

## Why no async

A stopwatch has one keyboard input, one screen output, no network, no disk. Async would be complete overkill. `std::time::Instant` + a blocking event poll is exactly the right amount of machinery.

## Why ratatui (vs raw crossterm)

I tried raw crossterm first. Got it working but the code to lay out a paragraph with a border was 4x the ratatui version. Ratatui pays for itself by ~30 lines of code; this app is 250.

## State model

Stopwatch state is just two fields:
- `accumulated: Duration` — total elapsed time during all RUNNING periods
- `started_at: Instant` — start of current RUNNING period (only meaningful when `running == true`)

Total elapsed time:
- If running: `accumulated + started_at.elapsed()`
- If paused: `accumulated`

This trick comes from John Walker's "Stopwatch" pattern — you can't just subtract `now - start` because pauses break that. Tracking accumulated separately makes pause/resume trivial.
