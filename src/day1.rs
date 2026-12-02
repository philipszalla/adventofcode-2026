use std::collections::HashMap;

use crate::common::Puzzle;

pub struct Part1 {}
impl Puzzle for Part1 {
    fn get_day(&self) -> usize {
        1
    }
    fn get_part(&self) -> usize {
        1
    }

    fn solve(&self, puzzle: &str) -> u64 {
        let mut list = get_list(puzzle);
        list.reverse();

        let mut result: u64 = 1;
        for (id, _) in &list[0..3] {
            result *= *id;
        }

        result
    }
}

pub struct Part2 {}
impl Puzzle for Part2 {
    fn get_day(&self) -> usize {
        1
    }
    fn get_part(&self) -> usize {
        2
    }

    fn solve(&self, puzzle: &str) -> u64 {
        let list = get_list(puzzle);

        let mut result: u64 = 1;
        for (id, _) in &list[0..3] {
            result *= *id;
        }

        result
    }
}

fn get_list(puzzle: &str) -> Vec<(u64, i32)> {
    let mut map = HashMap::new();
    let lines = puzzle.lines();

    for line in lines {
        let id: u64 = line.parse().expect("Failed to parse line to int!");

        let count = map.entry(id).or_insert(0);
        *count += 1;
    }

    let mut list: Vec<_> = map.iter().map(|x| (*x.0, *x.1)).collect();
    list.sort_by_key(|x| x.1);

    list
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_part1() {
        let puzzle = Part1 {};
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
    #[test]
    fn example_part2() {
        let puzzle = Part2 {};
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
        assert_eq!(193050, answer);
    }
}
