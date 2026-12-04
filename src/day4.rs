use crate::common::Puzzle;

const ALPHABET: &str = "roygbv";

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
            result += try_patterns(line, "");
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

    fn solve(&self, puzzle: &str) -> u64 {
        let mut lines = String::with_capacity(puzzle.len());

        for line in puzzle.lines() {
            lines.push_str(line);
        }

        try_patterns(&lines, "")
    }
}

fn try_patterns(line: &str, current: &str) -> u64 {
    if line.len() == current.len() {
        return line.len() as u64;
    }

    let next_char = line
        .chars()
        .nth(current.len())
        .expect("Pattern longer than line");

    if next_char != '?' {
        let mut pattern = String::from(current);
        pattern.push(next_char);

        if pattern_works(line, &pattern) {
            return pattern.len() as u64;
        }

        return try_patterns(line, &pattern);
    }

    let mut lowest = line.len() as u64;
    for char in ALPHABET.chars() {
        let mut pattern = String::from(current);
        pattern.push(char);

        if pattern_works(line, &pattern) {
            return pattern.len() as u64;
        }

        let maybe_lowest = try_patterns(line, &pattern);
        if maybe_lowest < lowest {
            lowest = maybe_lowest;
        }
    }

    lowest
}

fn pattern_works(line: &str, pattern: &str) -> bool {
    let cost = pattern.len();
    'delta: for delta in 0..cost {
        for i in 0..line.len() {
            let char = line.chars().nth(i).expect("Line index out of bound");
            let pattern_char = pattern
                .chars()
                .nth((delta + i) % cost)
                .expect("Pattern index out of bound");

            if char != '?' && char != pattern_char {
                continue 'delta;
            }
        }

        return true;
    }

    false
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
