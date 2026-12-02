use std::{fmt::Display, fs};

pub trait Puzzle {
    fn get_day(&self) -> usize;
    fn get_part(&self) -> usize;
    fn get_input(&self) -> String {
        let path = format!("puzzle_{}_{}.txt", self.get_day(), self.get_part());
        fs::read_to_string(path).expect("Unable to read file!")
    }

    fn solve(&self, puzzle: &str) -> u64;
}

impl Display for dyn Puzzle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Day {} Part {}", self.get_day(), self.get_part())
    }
}
