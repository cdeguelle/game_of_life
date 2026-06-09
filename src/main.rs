mod grid;
use std::time::Duration;
use crossterm::cursor;
use crossterm::ExecutableCommand;
use std::io::stdout;
use crossterm::terminal;
use crossterm::event::{self, Event, KeyCode};
use crossterm::style::{self, Stylize};
use grid::Grid;
use std::collections::VecDeque;

enum Mode {
    Editing,
    Simulation,
}

const PRESETS: &[(&str, &[usize], &[usize])] = &[
    ("Conway", &[3], &[2, 3]),
    ("HighLife", &[3, 6], &[2, 3]),
    ("Maze", &[3], &[1, 2, 3, 4, 5]),
    ("Day&Night", &[3, 6, 7, 8], &[3, 4, 6, 7, 8]),
];

fn draw_graph(population_history: &[usize], max_width: usize) {
    let bars = ['▁','▂','▃','▄','▅','▆','▇','█'];
    let max_pop = population_history.iter().cloned().max().unwrap_or(1) as f64;
    let start_idx = population_history.len().saturating_sub(max_width);
    for &pop in &population_history[start_idx..] {
        let idx = ((pop as f64 / max_pop) * 7.0).floor() as usize;
        print!("{}", bars[idx.min(7)]);
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    terminal::enable_raw_mode()?;
    let (mut term_width, mut term_height) = terminal::size()?;
    let mut grid = Grid::new(term_width as usize - 10, term_height as usize - 10);
    let mut paused = false;
    let mut delay_ms = 100;
    let mut generation: usize = 0;
    let mut mode = Mode::Simulation;
    let mut cursor_pos = (0, 0);
    let mut preset_idx: usize = 0;
    let mut population_history: VecDeque<usize> = VecDeque::new();
    
    grid.randomize();
    grid.display(Some(cursor_pos))?;
    stdout().execute(cursor::Hide)?;
    loop {
        for _ in 0..10 {
            if event::poll(Duration::from_millis(delay_ms / 10))? {
                match event::read()? {
                    Event::Resize(new_width, new_height) => {
                        term_width = new_width;
                        term_height = new_height;
                        grid = Grid::new(term_width as usize - 10, term_height as usize - 10);
                        generation = 0;
                        break;
                    }
                    Event::Key(key_event) => {
                        match key_event.code {
                            KeyCode::Char('q') => {
                                terminal::disable_raw_mode()?;
                                stdout().execute(cursor::Show)?;
                                return Ok(());
                            }
                            KeyCode::Char('r') => {
                                grid.randomize();
                                break;
                            }
                            KeyCode::Char('p') => {
                                paused = !paused;
                                break;
                            }
                            KeyCode::Char('+') => {
                                if delay_ms > 10 {
                                    delay_ms = delay_ms.saturating_sub(10);
                                }
                                break;
                            }
                            KeyCode::Char('-') => {
                                if delay_ms < 1000 {
                                    delay_ms = delay_ms.saturating_add(10);
                                }
                                break;
                            }
                            KeyCode::Char('g') => {
                                grid.load("pattern.txt")?;
                                break;
                            }
                            KeyCode::Char('s') => {
                                grid.save("save.txt")?;
                                break;
                            }
                            KeyCode::Char('l') => {
                                grid.load("save.txt")?;
                                break;
                            }
                            KeyCode::Char('e') => {
                                if let Mode::Simulation = mode {
                                    mode = Mode::Editing;
                                    paused = true;
                                } else {
                                    mode = Mode::Simulation;
                                    paused = false;
                                }
                                break;
                            }
                            KeyCode::Up => {
                                if let Mode::Editing = mode {
                                    if cursor_pos.1 > 0 {
                                        cursor_pos.1 -= 1;
                                    }
                                }
                                break;
                            }
                            KeyCode::Down => {
                                if let Mode::Editing = mode {
                                    if cursor_pos.1 < grid.height - 1 {
                                        cursor_pos.1 += 1;
                                    }
                                }
                                break;
                            }
                            KeyCode::Left => {
                                if let Mode::Editing = mode {
                                    if cursor_pos.0 > 0 {
                                        cursor_pos.0 -= 1;
                                    }
                                }
                                break;                            
                            }
                            KeyCode::Right => {
                                if let Mode::Editing = mode {
                                    if cursor_pos.0 < grid.width - 1 {
                                        cursor_pos.0 += 1;
                                    }
                                }
                                break;                            
                            }
                            KeyCode::Char(' ') => {
                                if let Mode::Editing = mode {
                                    let current_state = grid.get_cell(cursor_pos.0, cursor_pos.1);
                                    grid.set_cell(cursor_pos.0, cursor_pos.1, !current_state);
                                }
                                break;                            
                            }
                            KeyCode::Tab => {
                                preset_idx = (preset_idx + 1) % PRESETS.len();
                                let (_, birth, survive) = PRESETS[preset_idx];
                                grid.birth = birth.to_vec();
                                grid.survive = survive.to_vec();
                                grid.randomize();
                                break;
                            }
                            _ => {}
                        }
                    }
                    _ => {}
                }
            }
        }
        if !paused {
            grid.step();
            generation += 1;
            population_history.push_back(grid.count_alive());
            if population_history.len() > term_width as usize - 12{
                population_history.pop_front();
            }
        }
        let cursor = match mode {
            Mode::Editing => Some(cursor_pos),
            Mode::Simulation => None,
        };
        grid.display(cursor)?;
        print!("{}", "╔".to_string().bold().with(style::Color::Green));
        print!("{}", "═".repeat(term_width as usize - 10).to_string().bold().with(style::Color::Green));
        print!("{}", "╗".to_string().bold().with(style::Color::Green));
        print!("\r\n");
        print!("{}", "║ ".to_string().bold().with(style::Color::Green));
        print!("Generation: {} | Alive: {} | Delay: {}ms", generation.to_string().bold().with(style::Color::Red), grid.count_alive().to_string().bold().with(style::Color::Red), delay_ms.to_string().bold().with(style::Color::Red));
        print!("{}", " | [P] to pause/resume, [R] to randomize, [+] [-] to adjust speed, [G] to load a glider pattern, [E] to edit, [SPACE] to toggle cell in edit mode, [Q] to quit, [TAB] to switch preset");
        print!("Preset: {}", PRESETS[preset_idx].0.bold().with(style::Color::Blue));
        stdout().execute(cursor::MoveTo(term_width - 10, cursor::position()?.1))?;
        print!("{}", " ║".to_string().bold().with(style::Color::Green));
        print!("\r\n");
        print!("{}", "╚".to_string().bold().with(style::Color::Green));
        print!("{}", "═".repeat(term_width as usize - 10).to_string().bold().with(style::Color::Green));
        print!("{}", "╝".to_string().bold().with(style::Color::Green));
        print!("\r\n");
        print!("Population History: ");
        draw_graph(population_history.make_contiguous(), (term_width - 18) as usize);
    }
}