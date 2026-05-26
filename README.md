# rust-cli-stopwatch

A terminal stopwatch. Big-number TUI, lap times, pause/resume. Built as a weekend Rust learning project — see [notes-on-rust-cli-ergonomics](https://github.com/ozinkovskyi/personal-blog) for what I learned.

## Demo

```
$ stopwatch
   ┌──────────────────────────────────────┐
   │                                      │
   │            00:02:34.18               │
   │                                      │
   │  ENTER: lap   SPACE: pause   q: quit │
   │                                      │
   │  Laps:                               │
   │    1. 00:00:42.13                    │
   │    2. 00:00:51.27 (delta +9.14)      │
   │    3. 00:01:00.78 (delta +9.51)      │
   │                                      │
   └──────────────────────────────────────┘
```

## Install

```bash
cargo install --git https://github.com/ozinkovskyi/rust-cli-stopwatch
```

Or build from source:

```bash
git clone https://github.com/ozinkovskyi/rust-cli-stopwatch
cd rust-cli-stopwatch
cargo install --path .
```

## Usage

```bash
stopwatch              # start immediately
stopwatch --paused     # start paused (useful for "ready, set, go")
stopwatch --countdown 30   # countdown from 30 seconds
```

Keys:
- `space` — pause / resume
- `enter` — record a lap
- `r` — reset
- `q` — quit

## Docs

- [Architecture](./docs/architecture.md)
- [Design choices](./docs/design-choices.md)
