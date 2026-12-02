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
}
