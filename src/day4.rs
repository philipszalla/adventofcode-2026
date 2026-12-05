use crate::common::Puzzle;

pub struct Part1 {}
impl Puzzle for Part1 {
    fn get_day(&self) -> usize {
        4
    }
    fn get_part(&self) -> usize {
        1
    }

    // 6633 too low
    fn solve(&self, puzzle: &str) -> u64 {
        let mut result: u64 = 0;

        for line in puzzle.lines() {
            result += try_patterns(line);
        }

        result
    }
}

pub struct Part2 {}
impl Puzzle for Part2 {
    fn get_day(&self) -> usize {
        4
    }
    fn get_part(&self) -> usize {
        2
    }

    // pre compute patterns: interrupted unit test at 30+GB RAM
    // recursion, too slow
    // iteration, too slow
    fn solve(&self, puzzle: &str) -> u64 {
        let mut lines = String::with_capacity(puzzle.len());

        for line in puzzle.lines() {
            lines.push_str(line);
        }

        try_patterns(&lines)
    }
}

fn try_patterns(line: &str) -> u64 {
    'i: for i in 1..line.len() {
        for j in 0..i {
            let mut char = '?';

            let mut k: usize = j;
            while k < line.len() {
                let current = line.chars().nth(k).expect("Line index out of range");
                k += i;

                if current == '?' {
                    continue;
                }

                if char == '?' {
                    char = current;
                }

                if char != current {
                    continue 'i;
                }
            }
        }

        return i as u64;
    }

    line.len() as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_part1() {
        let puzzle = Part1 {};

        let answer = puzzle.solve("rgbrgbrgbr");
        assert_eq!(3, answer);

        let answer = puzzle.solve("?rv");
        assert_eq!(2, answer);

        let answer = puzzle.solve("o??v???y");
        assert_eq!(5, answer);

        let answer = puzzle.solve("??bg?v??");
        assert_eq!(4, answer);

        let answer = puzzle.solve("??b?????");
        assert_eq!(1, answer);

        let answer = puzzle.solve("???");
        assert_eq!(1, answer);

        let answer = puzzle.solve(
            "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???",
        );
        assert_eq!(16, answer);
    }

    #[test]
    fn example_part2() {
        let puzzle = Part2 {};

        let answer = puzzle.solve(
            "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r",
        );
        assert_eq!(16, answer);
    }
}
