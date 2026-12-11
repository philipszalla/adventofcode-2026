mod common;
mod day1;
mod day2;
mod day3;
mod day3_2;
mod day4;
mod day5;
mod day6;
mod day7;
mod day8;
mod day9;
mod day10;
mod day11;

use std::{env, io, time::Instant};

fn main() {
    let puzzles: Vec<Box<dyn crate::common::Puzzle>> = vec![
        Box::from(crate::day1::Part1 {}),
        Box::from(crate::day1::Part2 {}),
        Box::from(crate::day2::Part1 {}),
        Box::from(crate::day2::Part2 {}),
        Box::from(crate::day3::Part1 {}),
        Box::from(crate::day3_2::Part2 {}),
        Box::from(crate::day4::Part1 {}),
        Box::from(crate::day4::Part2 {}),
        Box::from(crate::day5::Part1 {}),
        Box::from(crate::day5::Part2 {}),
        Box::from(crate::day6::Part1 {}),
        Box::from(crate::day7::Part1 {}),
        Box::from(crate::day8::Part1 {}),
        Box::from(crate::day8::Part2 {}),
        Box::from(crate::day9::Part1 {}),
        Box::from(crate::day10::Part1 {}),
        Box::from(crate::day10::Part2 {}),
        Box::from(crate::day11::Part1 {}),
    ];

    let option = get_option(&puzzles);
    let puzzle = puzzles.get(option - 1).expect("Option not found!");

    println!("Running: {}", puzzle);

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

fn get_option(puzzles: &[Box<dyn crate::common::Puzzle>]) -> usize {
    let arg = env::args().nth(1);
    match arg {
        Some(string) => match string.trim().parse::<usize>() {
            Ok(option) => return option,
            Err(_) => println!("Unable to read argument: {}", string),
        },
        _ => (),
    }

    println!("Implemented puzzles:");

    let mut index = 0;
    for puzzle in puzzles {
        index += 1;
        println!("[{:2}] {}", index, puzzle);
    }

    println!("\nPlease enter your option: ");

    let mut selected = String::new();
    io::stdin()
        .read_line(&mut selected)
        .expect("Failed to read option");

    let selected: usize = selected.trim().parse().expect("Please type a number!");

    println!();

    selected
}
