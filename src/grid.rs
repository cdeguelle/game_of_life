use rand::Rng;
use crossterm::cursor;
use std::{io::stdout, fs};
use crossterm::ExecutableCommand;
use crossterm::style::{self, Stylize};

pub struct Grid {
    pub width: usize,
    pub height: usize,
    cells: Vec<bool>,
}

impl Grid {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            cells: vec![false; width * height],
        }
    }

    pub fn get_cell(&self, x: usize, y: usize) -> bool {
        self.cells[y * self.width + x]
    }

    pub fn set_cell(&mut self, x: usize, y: usize, state: bool) {
        self.cells[y * self.width + x] = state;
    }

    pub fn randomize(&mut self) {
        let mut rng = rand::rng();
        self.cells.iter_mut().for_each(|cell| {
            *cell = rng.random::<bool>();
        });
    }

    pub fn display(&self, cursor_pos: Option<(usize, usize)>) {
        stdout().execute(cursor::MoveTo(0, 0)).unwrap();
        for y in 0..self.height {
            for x in 0..self.width {
                let cell_char = if self.get_cell(x, y) { "█" } else { " " };
                print!(
                    "{}",
                    if let Some((cx, cy)) = cursor_pos {
                        if x == cx && y == cy {
                            let cursor_char = if self.get_cell(x, y) { "█" } else { "▒" };
                            cursor_char.bold().with(style::Color::Yellow)
                        } else {
                            cell_char.with(style::Color::White)
                        }
                    } else {
                        cell_char.with(style::Color::White)
                    }
                );
            }
            print!("\r\n");
        }
    }

    pub fn count_live_neighbors(&self, x: usize, y: usize) -> usize {
        let mut count = 0;
        for dy in -1..=1 {
            for dx in -1..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                let nx = (x as isize + dx).rem_euclid(self.width as isize) as usize;
                let ny = (y as isize + dy).rem_euclid(self.height as isize) as usize;
                if self.get_cell(nx, ny) {
                    count += 1;
                }
            }
        }
        count
    }

    pub fn step(&mut self) {
        let mut new_cells = self.cells.clone();
        for y in 0..self.height {
            for x in 0..self.width {
                let live_neighbors = self.count_live_neighbors(x, y);
                let idx = y * self.width + x;
                new_cells[idx] = match (self.cells[idx], live_neighbors) {
                    (true, 2) | (true, 3) => true,
                    (false, 3) => true,
                    _ => false,
                };
            }
        }
        self.cells = new_cells;
    }

    pub fn count_alive(&self) -> usize {
        self.cells.iter().filter(|&&cell| cell).count()
    }

    pub fn load_pattern(&mut self, path: &str) {
        let content = fs::read_to_string(path).expect("Failed to read pattern file");
        for (y, line) in content.lines().enumerate() {
            for (x, ch) in line.chars().enumerate() {
                if x < self.width && y < self.height {
                    self.set_cell(x, y, ch == 'O');
                }
            }
        }
    }
}