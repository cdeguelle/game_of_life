# 🧬 Game of Life

A terminal-based Conway's Game of Life simulation written in Rust, with interactive controls, an editor mode, and a colorful stats bar.

![Rust](https://img.shields.io/badge/Rust-1.70+-orange?logo=rust)
![License](https://img.shields.io/badge/license-MIT-blue)

## Preview

![screenshot](screenshot_preview.png)

## Features

- **Live simulation** following Conway's 4 rules
- **Toroidal grid** — edges wrap around (left↔right, top↔bottom)
- **Interactive editor** — place and remove cells manually with a cursor
- **Customizable rules** — cycle through preset rule sets with `Tab`
- **Pattern loader** — load patterns from a text file
- **Save & load** — save the current state and reload it later
- **Population graph** — ASCII graph showing population over time
- **Speed control** — adjust simulation speed on the fly
- **Terminal resize** — grid adapts automatically when the terminal is resized
- **Colorful stats bar** — generation count, alive cells, delay, active preset

## Controls

| Key        | Action                           |
| ---------- | -------------------------------- |
| `P`        | Pause / Resume                   |
| `R`        | Randomize the grid               |
| `E`        | Toggle editor mode               |
| `G`        | Load `pattern.txt`               |
| `S`        | Save current state to `save.txt` |
| `L`        | Load state from `save.txt`       |
| `Tab`      | Cycle through rule presets       |
| `+`        | Speed up                         |
| `-`        | Slow down                        |
| Arrow keys | Move cursor _(editor mode)_      |
| `Space`    | Toggle cell _(editor mode)_      |
| `Q`        | Quit                             |

## Rule Presets

| Name        | Birth      | Survive       | Description                                |
| ----------- | ---------- | ------------- | ------------------------------------------ |
| Conway      | 3          | 2, 3          | The classic Game of Life                   |
| HighLife    | 3, 6       | 2, 3          | Produces self-replicating patterns         |
| Maze        | 3          | 1-5           | Generates labyrinth-like structures        |
| Day & Night | 3, 6, 7, 8 | 3, 4, 6, 7, 8 | Symmetric — dead and alive behave the same |

## Installation

Make sure you have [Rust](https://rustup.rs/) installed, then:

```bash
git clone https://github.com/cdeguelle/game_of_life
cd game_of_life
cargo run --release
```

## Pattern File Format

Create a `pattern.txt` file in the project root using `.` for dead cells and `O` for alive cells:

```txt
.O.
..O
OOO
```

This example loads a **Glider** — the most iconic Game of Life pattern, which travels diagonally across the grid indefinitely.

You can find more patterns on [ConwayLife.com](https://conwaylife.com/wiki/Main_Page).

## Project Structure

```bash
src/
├── main.rs   — game loop, input handling, rendering
└── grid.rs   — Grid struct, simulation logic, save/load
```

## Dependencies

- [`crossterm`](https://crates.io/crates/crossterm) — terminal rendering and input handling
- [`rand`](https://crates.io/crates/rand) — random grid initialization

## License

MIT
