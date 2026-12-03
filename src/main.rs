mod common;
mod day1;
mod day2;
mod day3;
mod day3_2;

use std::{io, time::Instant};

fn main() {
    println!("Implemented puzzles:");

    let puzzles: Vec<Box<dyn crate::common::Puzzle>> = vec![
        Box::from(crate::day1::Part1 {}),
        Box::from(crate::day1::Part2 {}),
        Box::from(crate::day2::Part1 {}),
        Box::from(crate::day2::Part2 {}),
        Box::from(crate::day3::Part1 {}),
        Box::from(crate::day3_2::Part2 {}),
    ];

    let mut option = 0;
    for puzzle in &puzzles {
        option += 1;
        println!("[{:2}] {}", option, puzzle);
    }

    println!("\nPlease enter your option: ");

    let mut selected = String::new();
    io::stdin()
        .read_line(&mut selected)
        .expect("Failed to read option");

    let selected: usize = selected.trim().parse().expect("Please type a number!");

    let puzzle = puzzles.get(selected - 1).expect("Option not found!");

    println!();

    let input = puzzle.get_input();

    let now = Instant::now();
    let answer = puzzle.solve(&input);
    let elapsed_time = now.elapsed();

    println!(
        "Answer: {}\nDuration: {}s {}ms {}µs {}ns",
        answer,
        elapsed_time.as_secs(),
        elapsed_time.subsec_millis(),
        elapsed_time.subsec_micros() - (elapsed_time.subsec_millis() * 1_000),
        elapsed_time.subsec_nanos() - (elapsed_time.subsec_micros() * 1_000)
    );
}
