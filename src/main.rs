use crossterm::{
    cursor,
    event::{self, Event, KeyCode},
    style::{Color, Print, ResetColor, SetForegroundColor},
    terminal::{self, Clear, ClearType},
    ExecutableCommand,
};
use rand::Rng;
use std::{
    io::{stdout, Write},
    thread,
    time::{Duration, Instant},
};

#[derive(Clone)]
struct Drop {
    y: u16,
    symbols: Vec<char>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut stdout = stdout();
    terminal::enable_raw_mode()?;
    stdout.execute(terminal::EnterAlternateScreen)?;

    let mut rng = rand::rng();
    let (mut cols, mut rows) = terminal::size()?;

    let drop_len = 8;

    // Per-column: list of drops (each drop has its own y & symbols)
    let mut columns: Vec<Vec<Drop>> = (0..cols)
        .map(|_| {
            vec![Drop {
                y: rng.random_range(0..rows),
                symbols: (0..drop_len)
                    .map(|_| rng.random_range(33u8..126u8) as char)
                    .collect(),
            }]
        })
        .collect();

    let mut speeds: Vec<u64> = (0..cols).map(|_| rng.random_range(100..201)).collect();
    let mut last_updates: Vec<Instant> = (0..cols).map(|_| Instant::now()).collect();
    let mut last_symbol_update: Vec<Instant> = (0..cols).map(|_| Instant::now()).collect();

    'outer: loop {
        // Handle quit & resize
        if event::poll(Duration::from_millis(1))? {
            match event::read()? {
                Event::Key(key_event) => match key_event.code {
                    KeyCode::Char('q') | KeyCode::Esc => break 'outer,
                    _ => {}
                },
                Event::Resize(new_cols, new_rows) => {
                    cols = new_cols;
                    rows = new_rows;

                    columns = (0..cols)
                        .map(|_| {
                            vec![Drop {
                                y: rng.random_range(0..rows),
                                symbols: (0..drop_len)
                                    .map(|_| rng.random_range(33u8..126u8) as char)
                                    .collect(),
                            }]
                        })
                        .collect();

                    speeds = (0..cols).map(|_| rng.random_range(100..201)).collect();
                    last_updates = (0..cols).map(|_| Instant::now()).collect();
                    last_symbol_update = (0..cols).map(|_| Instant::now()).collect();
                }
                _ => {}
            }
        }

        stdout.execute(Clear(ClearType::All))?;

        for x in (0..cols as usize).step_by(2) {
            // Update column if enough time has passed
            if last_updates[x].elapsed() >= Duration::from_millis(speeds[x]) {
                for drop in &mut columns[x] {
                    drop.y = (drop.y + 1) % rows;
                }
                last_updates[x] = Instant::now();

                // Spawn new drop when the first one hits y == 40
                if !columns[x].is_empty() && columns[x][0].y == 40 {
                    columns[x].push(Drop {
                        y: 0,
                        symbols: (0..drop_len)
                            .map(|_| rng.random_range(33u8..126u8) as char)
                            .collect(),
                    });
                }
            }

            // Update symbols every 500 ms
            if last_symbol_update[x].elapsed() >= Duration::from_millis(500) {
                for drop in &mut columns[x] {
                    drop.symbols = (0..drop_len)
                        .map(|_| rng.random_range(33u8..126u8) as char)
                        .collect();
                }
                last_symbol_update[x] = Instant::now();
            }

            // Draw each drop in this column
            for drop in &columns[x] {
                for i in 0..drop_len {
                    let char_y = (drop.y as i16 - i as i16).rem_euclid(rows as i16) as u16;
                    let ch = drop.symbols[i];
                    if i == 0 {
                        stdout.execute(cursor::MoveTo(x as u16, char_y))?;
                        stdout.execute(SetForegroundColor(Color::White))?;
                        stdout.execute(Print(ch))?;
                    } else {
                        stdout.execute(cursor::MoveTo(x as u16, char_y))?;
                        stdout.execute(SetForegroundColor(Color::Green))?;
                        stdout.execute(Print(ch))?;
                    }
                }
            }

            // Remove old drops that are too far down
            columns[x].retain(|d| d.y < rows + drop_len as u16);
        }

        stdout.flush()?;
        thread::sleep(Duration::from_millis(50));
    }

    terminal::disable_raw_mode()?;
    stdout.execute(terminal::LeaveAlternateScreen)?;
    stdout.execute(ResetColor)?;
    Ok(())
}
