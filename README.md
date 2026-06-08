# 🧬 Game of Life

A terminal-based Conway's Game of Life simulation written in Rust, with interactive controls, an editor mode, and a colorful stats bar.

![Rust](https://img.shields.io/badge/Rust-1.70+-orange?logo=rust)
![License](https://img.shields.io/badge/license-MIT-blue)

## Preview

```
█ █  ██   █    █  █
 █  █  █ █ █  ██ █
█ █  ██   █    █  █
╔════════════════════════════════════════════════════════════════════════════════════╗
║ Generation: 42 │ Alive: 1234 │ Delay: 100ms │ [E]dit [P]ause [R]eset [Q]uit [+/-]  ║
╚════════════════════════════════════════════════════════════════════════════════════╝
```

## Features

- **Live simulation** following Conway's 4 rules
- **Toroidal grid** — edges wrap around (left↔right, top↔bottom)
- **Interactive editor** — place and remove cells manually with a cursor
- **Pattern loader** — load patterns from a text file
- **Speed control** — adjust simulation speed on the fly
- **Colorful stats bar** — generation count, alive cells, current delay

## Controls

| Key        | Action                      |
| ---------- | --------------------------- |
| `P`        | Pause / Resume              |
| `R`        | Randomize the grid          |
| `E`        | Toggle editor mode          |
| `G`        | Load `pattern.txt`          |
| `+`        | Speed up                    |
| `-`        | Slow down                   |
| Arrow keys | Move cursor _(editor mode)_ |
| `Space`    | Toggle cell _(editor mode)_ |
| `Q`        | Quit                        |

## Installation

Make sure you have [Rust](https://rustup.rs/) installed, then:

```bash
git clone https://github.com/your-username/game_of_life
cd game_of_life
cargo run --release
```

## Pattern File Format

Create a `pattern.txt` file in the project root using `.` for dead cells and `O` for alive cells:

```
.O.
..O
OOO
```

This example loads a **Glider** — the most iconic Game of Life pattern, which travels diagonally across the grid indefinitely.

You can find more patterns on [ConwayLife.com](https://conwaylife.com/wiki/Main_Page).

## Dependencies

- [`crossterm`](https://crates.io/crates/crossterm) — terminal rendering and input handling
- [`rand`](https://crates.io/crates/rand) — random grid initialization

## License

MIT
