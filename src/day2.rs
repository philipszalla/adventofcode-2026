use std::collections::HashMap;

use crate::common::Puzzle;

const SEQUENCE: &str = "roygbvroygbv";

pub struct Part1 {}
impl Puzzle for Part1 {
    fn get_day(&self) -> usize {
        2
    }
    fn get_part(&self) -> usize {
        1
    }

    fn solve(&self, puzzle: &str) -> u64 {
        let mut pos = 'r';

        let mut steps: u64 = 0;
        for target in puzzle.chars() {
            let start = SEQUENCE.find(pos).expect("Unkown waypoint");
            let end = SEQUENCE[(start + 1)..]
                .find(target)
                .expect("Unkown waypoint");

            steps += (end + 1) as u64;
            pos = target;
        }

        steps
    }
}

pub struct Part2 {}
impl Puzzle for Part2 {
    fn get_day(&self) -> usize {
        2
    }
    fn get_part(&self) -> usize {
        1
    }

    fn solve(&self, puzzle: &str) -> u64 {
        let mut map = HashMap::new();
        let mut total: usize = 0;
        for wp in puzzle.chars() {
            let count = map.entry(wp).or_insert(0 as u64);
            *count += 1;

            total += 1;
        }

        let mut pos = 'r';

        let mut steps: u64 = 0;
        let mut i = 0;
        while i < total {
            i += 1;

            let start = SEQUENCE.find(pos).expect("Unkown waypoint");

            let mut target: char = '\0';
            let mut max_steps: u64 = 0;
            for (char, count) in &map {
                if *count == 0 {
                    continue;
                }

                let end = SEQUENCE[(start + 1)..]
                    .find(*char)
                    .expect("Unkown waypoint");
                let possible_steps = (end + 1) as u64;
                if possible_steps > max_steps {
                    max_steps = possible_steps;
                    target = *char;
                }
            }

            map.entry(target).and_modify(|count: &mut u64| *count -= 1);

            steps += max_steps;
            pos = target;
        }

        steps
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_part1() {
        let puzzle = Part1 {};

        let answer = puzzle.solve("obbvb");
        assert_eq!(16, answer);

        let answer = puzzle.solve("roygbv");
        assert_eq!(11, answer);

        let answer = puzzle.solve("vbgyor");
        assert_eq!(30, answer);

        let answer = puzzle.solve("vvvvvv");
        assert_eq!(35, answer);
    }

    #[test]
    fn example_part2() {
        let puzzle = Part2 {};

        let answer = puzzle.solve("rybryb");
        assert_eq!(32, answer);

        let answer = puzzle.solve("vrvbvg");
        assert_eq!(33, answer);

        let answer = puzzle.solve("groovyyoyo");
        assert_eq!(55, answer);

        let answer = puzzle.solve("roygbvroygbvroygbv");
        assert_eq!(103, answer);
    }
}
