//! Writes everything Kisla does to pictures, to be looked at: a page for every ten films,
//! a row for each film and its pictures side by side; and a list of what is on which row.
//!
//! ```text
//! cargo run --release -p kislap-mascot --example sheet -- FOLDER
//! ```

use kislap_mascot::{ink, paint, Act, Board, Event, Kisla, Look, Part, Sprite, HIGH, ROOM_HIGH, ROOM_WIDE, WIDE};

fn main() {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "target/scratch/kisla".to_owned());
    std::fs::create_dir_all(&folder).expect("the folder for the sheets");
    let scale = 2u32;
    let (across, down) = (12u32, 10usize);
    let (cell_wide, cell_high) = (WIDE as u32 * scale + 2, HIGH as u32 * scale + 2);
    let mut index = String::new();
    for (page, acts) in Act::ALL.chunks(down).enumerate() {
        let mut picture = image::RgbImage::from_pixel(
            across * cell_wide,
            acts.len() as u32 * cell_high,
            image::Rgb([9, 9, 11]),
        );
        for (row, act) in acts.iter().enumerate() {
            let film = act.film();
            index.push_str(&format!(
                "page {:02} row {:2}: {} ({} pictures, {} a second)\n",
                page + 1,
                row + 1,
                film.name,
                film.frames,
                film.fps
            ));
            for column in 0..across.min(film.frames) {
                // A long film is shown by pictures taken evenly from it.
                let frame = if film.frames <= across {
                    column
                } else {
                    column * film.frames / across
                };
                let sprite = Sprite::of(&film.frame(frame));
                for (y, cells) in sprite.cells.iter().enumerate() {
                    for (x, key) in cells.iter().enumerate() {
                        let Some(color) = ink(*key) else {
                            continue;
                        };
                        for dy in 0..scale {
                            for dx in 0..scale {
                                picture.put_pixel(
                                    column * cell_wide + x as u32 * scale + dx,
                                    row as u32 * cell_high + y as u32 * scale + dy,
                                    image::Rgb(color),
                                );
                            }
                        }
                    }
                }
            }
        }
        picture
            .save(format!("{folder}/films-{:02}.png", page + 1))
            .expect("a sheet written");
    }
    std::fs::write(format!("{folder}/index.txt"), index).expect("the list written");
    println!("{} films in {folder}", Act::ALL.len());
    rooms(&folder);
}

/// Her room at a few hours of the day, with her doing a few of the things she does in it.
fn rooms(folder: &str) {
    let scale = 3u32;
    let views: [(f32, bool, f32, Board, Option<Event>, f64); 6] = [
        (10.0, false, 0.0, Board::Formula, Some(Event::Hello), 2.5),
        (14.0, false, -1.0, Board::Wave, Some(Event::Placed(Part::Led)), 3.2),
        (18.0, true, 1.0, Board::Loop, Some(Event::Probed), 4.0),
        (21.0, true, 0.0, Board::Code, Some(Event::Coding), 6.0),
        (23.0, false, 0.6, Board::Check, Some(Event::Solved), 2.0),
        (8.0, false, -0.6, Board::Chart, None, 140.0),
    ];
    let (wide, high) = (ROOM_WIDE as u32 * scale, ROOM_HIGH as u32 * scale);
    let mut picture = image::RgbImage::from_pixel(wide * 2 + 6, (high + 6) * 3, image::Rgb([9, 9, 11]));
    for (view, (hour, december, pan, board, event, seconds)) in views.into_iter().enumerate() {
        let mut kisla = Kisla::new();
        for _ in 0..120 {
            kisla.tick(0.05);
        }
        if let Some(event) = event {
            kisla.notice(event);
        }
        for _ in 0..(seconds / 0.05) as usize {
            kisla.tick(0.05);
        }
        let mut trace = [0.0f32; 10];
        for (step, value) in trace.iter_mut().enumerate() {
            *value = (step as f32 * 0.9).sin();
        }
        let look = Look {
            hour,
            december,
            pan,
            board,
            trace,
            coding: board == Board::Code,
            prizes: view as u32 * 2,
            books: view as u32 * 5,
            time: seconds,
            ..Look::default()
        };
        let room = paint(&look, &kisla, &kisla.pose(Some((-0.8, 0.0))));
        let (left, top) = ((view as u32 % 2) * (wide + 6), (view as u32 / 2) * (high + 6));
        for y in 0..ROOM_HIGH as u32 {
            for x in 0..ROOM_WIDE as u32 {
                let pixel = room.pixels[y as usize * ROOM_WIDE + x as usize];
                for dy in 0..scale {
                    for dx in 0..scale {
                        picture.put_pixel(left + x * scale + dx, top + y * scale + dy, image::Rgb([pixel[0], pixel[1], pixel[2]]));
                    }
                }
            }
        }
    }
    picture.save(format!("{folder}/rooms.png")).expect("the rooms written");
}
