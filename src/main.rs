mod grid;
use std::time::Duration;
use crossterm::cursor;
use crossterm::ExecutableCommand;
use std::io::stdout;
use crossterm::terminal;
use crossterm::event::{self, Event, KeyCode};
use crossterm::style::{self, Stylize};
use grid::Grid;

enum Mode {
    Editing,
    Simulation,
}

fn main() {
    terminal::enable_raw_mode().unwrap();
    let (term_width, term_height) = terminal::size().unwrap();
    let mut grid = Grid::new(term_width as usize - 10, term_height as usize - 3);
    let mut paused = false;
    let mut delay_ms = 100;
    let mut generation: usize = 0;
    let mut mode = Mode::Simulation;
    let mut cursor_pos = (0, 0);
    
    grid.randomize();
    grid.display(Some(cursor_pos));
    stdout().execute(cursor::Hide).unwrap();
    loop {
        for _ in 0..10 {
            if event::poll(Duration::from_millis(delay_ms / 10)).unwrap() {
                if let Event::Key(key_event) = event::read().unwrap() {
                    match key_event.code {
                        KeyCode::Char('q') => {
                            terminal::disable_raw_mode().unwrap();
                            stdout().execute(cursor::Show).unwrap();
                            return;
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
                            grid.load_pattern("pattern.txt");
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
                        _ => {}
                    }
                }
            }
        }
        if !paused {
            grid.step();
            generation += 1;
        }
        let cursor = match mode {
            Mode::Editing => Some(cursor_pos),
            Mode::Simulation => None,
        };
        grid.display(cursor);
        print!("{}", "╔".to_string().bold().with(style::Color::Green));
        print!("{}", "═".repeat(term_width as usize - 10).to_string().bold().with(style::Color::Green));
        print!("{}", "╗".to_string().bold().with(style::Color::Green));
        print!("\r\n");
        print!("{}", "║ ".to_string().bold().with(style::Color::Green));
        print!("Generation: {} | Alive: {} | Delay: {}ms", generation.to_string().bold().with(style::Color::Red), grid.count_alive().to_string().bold().with(style::Color::Red), delay_ms.to_string().bold().with(style::Color::Red));
        print!("{}", " | Press 'p' to pause/resume, 'r' to randomize, '+'/'-' to adjust speed, 'g' to load a glider pattern, 'e' to edit, 'space' to toggle cell in edit mode, 'q' to quit");
        stdout().execute(cursor::MoveTo(term_width - 10, cursor::position().unwrap().1)).unwrap();
        print!("{}", " ║".to_string().bold().with(style::Color::Green));
        print!("\r\n");
        print!("{}", "╚".to_string().bold().with(style::Color::Green));
        print!("{}", "═".repeat(term_width as usize - 10).to_string().bold().with(style::Color::Green));
        print!("{}", "╝".to_string().bold().with(style::Color::Green));
    }
}