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
            result += process_line(line);
        }

        result
    }
}

fn generate_patterns<'a>(line: &str, all: &mut Vec<&'a str>, current: &'a str) {
    if line.len() == current.len() {
        return;
    }

    let next_char = line
        .chars()
        .nth(current.len())
        .expect("Pattern longer than line");

    if next_char != '?' {
        let mut pattern = String::from(current);
        pattern.push(next_char);

        let new = pattern.leak();
        all.push(new);
        generate_patterns(line, all, new);
        return;
    }

    for char in ALPHABET.chars() {
        let mut pattern = String::from(current);
        pattern.push(char);

        let new = pattern.leak();
        all.push(new);

        generate_patterns(line, all, new);
    }
}

fn process_line(line: &str) -> u64 {
    let mut patterns: Vec<&str> = Vec::with_capacity(2000);
    generate_patterns(line, &mut patterns, "");
    patterns.sort_by(|a, b| a.len().cmp(&b.len()));

    for pattern in patterns {
        if !pattern_works(line, pattern) {
            continue;
        }

        return pattern.len() as u64;
    }

    panic!("No pattern found {}", line);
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
}
