use std::collections::HashMap;

use crate::common::Puzzle;

pub struct Day1 {}
impl Puzzle for Day1 {
    fn get_day(&self) -> usize {
        1
    }
    fn get_part(&self) -> usize {
        1
    }

    fn solve(&self, puzzle: &str) -> u64 {
        let mut map = HashMap::new();
        let lines = puzzle.lines();

        for line in lines {
            let id: u64 = line.parse().expect("Failed to parse line to int!");

            let count = map.entry(id).or_insert(0);
            *count += 1;
        }

        let mut list: Vec<_> = map.iter().collect();
        list.sort_by_key(|x| x.1);
        list.reverse();

        let mut result: u64 = 1;
        for (id, _) in &list[0..3] {
            result *= *id;
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_part1() {
        let puzzle = Day1 {};
        let answer = puzzle.solve(
            "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
",
        );
        assert_eq!(186276, answer);
    }
}
