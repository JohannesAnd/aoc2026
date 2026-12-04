mod answer;
mod days;
mod input;
mod utils;

use std::time::Instant;

pub use answer::Answer;
pub use input::Input;
pub use utils::vec2::{Vec2, v2};

const USAGE: &str = "usage: cargo run --release -- [day] [part]";

fn main() {
    let args: Vec<u32> = std::env::args()
        .skip(1)
        .map(|arg| arg.parse().unwrap_or_else(|_| panic!("{USAGE}")))
        .collect();

    let all_days: Vec<u32> = (1..=days::DAYS.len() as u32).collect();
    let (selected_days, parts) = match args.as_slice() {
        [] => (all_days, vec![1, 2]),
        [day] => (vec![*day], vec![1, 2]),
        [day, part] => (vec![*day], vec![*part]),
        _ => panic!("{USAGE}"),
    };

    for day in selected_days {
        run_day(day, &parts);
    }
}

fn run_day(day: u32, parts: &[u32]) {
    let Some(&(part1, part2)) = days::DAYS.get(day as usize - 1) else {
        eprintln!("Day {day} is not implemented");
        return;
    };
    let input = match Input::load(day) {
        Ok(input) => input,
        Err(_) => {
            println!("Day {day:02}: missing inputs/day{day:02}.txt");
            return;
        }
    };

    for &part in parts {
        let solver = match part {
            1 => part1,
            2 => part2,
            _ => panic!("part must be 1 or 2\n{USAGE}"),
        };
        let start = Instant::now();
        let answer = solver(&input);
        println!("Day {day:02} part {part}: {answer:<20} ({:.2?})", start.elapsed());
    }
}
