# Design choices

## Centiseconds, not milliseconds

Stopwatch readouts traditionally show 2 decimal places (centiseconds). 3 decimals (milliseconds) feel jittery — the last digit changes 10x per second and adds no useful info.

## Big number, monochrome

I tried a multi-color animated digital-clock font. Looked tacky. Single bold green/yellow number is faster to read at a glance.

Color meaning: green = running, yellow = paused. No red — I considered red for countdown nearing zero, but red on a successful "ready, set, go" countdown felt wrong.

## Lap delta in absolute seconds, not formatted

`(delta +9.14)` instead of `(delta +00:00:09.14)`. The latter is information-dense but harder to scan. For laps the second-level granularity is enough.

## No lap list scrolling

If you record more laps than fit on screen, the older ones scroll off. I considered adding a scrollable lap list — decided against. If you're recording 100+ laps in a stopwatch you probably want a different tool.

## CLI flags I considered but didn't add

- `--no-color` — for piping into other tools. Stopwatch isn't really meant for piping; the TUI takes over the terminal anyway.
- `--theme dark|light` — light theme handling is a rabbit hole. Single dark palette is fine.
- `--save-laps file.csv` — would be useful for runners. Out of scope for v1.
- `--start-on-key` — could be useful for "press SPACE to start" UX. I went with `--paused` flag instead, which achieves the same thing more simply.

## What I'd add if I came back to this

1. Per-lap notes (`enter` to lap, `n` to attach a note)
2. Save laps to CSV on quit (re-think the "out of scope" call above)
3. Replay mode that re-plays a saved CSV in real time

None of these are pressing.
