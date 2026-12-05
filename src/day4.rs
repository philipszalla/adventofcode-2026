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

    fn solve(&self, puzzle: &str) -> u64 {
        let mut lines = String::with_capacity(puzzle.len());

        for line in puzzle.lines() {
            lines.push_str(line);
        }

        try_patterns(&lines)
    }
}

fn try_patterns(line_str: &str) -> u64 {
    let line: Vec<_> = line_str.chars().collect();
    let mut pattern = Vec::with_capacity(line.len());

    let mut randoms = Vec::with_capacity(line.len());

    println!("line length: {}", line.len());

    for i in 0..line.len() {
        println!("pattern length: {}", i + 1);

        let char = *line.get(i).expect("Line index out of bound");
        pattern.push(char);

        if char == '?' {
            randoms.push(i);
        }

        if randoms.len() == 0 {
            if pattern_works(&line, &pattern) {
                return (i + 1) as u64;
            }
        } else {
            let combinations = ALPHABET
                .len()
                .pow((randoms.len() as i32).try_into().unwrap());

            for c in 0..combinations {
                for r in 0..randoms.len() {
                    let random_char_index =
                        (c / ALPHABET.len().pow((r as i32).try_into().unwrap())) % ALPHABET.len();

                    let random_char = ALPHABET
                        .chars()
                        .nth(random_char_index)
                        .expect("ALPHABET index out of bound");
                    let random = randoms.get(r).expect("randoms index out of bound");

                    let char = pattern
                        .get_mut(*random)
                        .expect("Pattern index out of bound");
                    *char = random_char;
                }

                if pattern_works(&line, &pattern) {
                    return (i + 1) as u64;
                }
            }
        }
    }

    panic!("Found no pattern for: {}", line_str)
}

fn pattern_works(line: &[char], pattern: &[char]) -> bool {
    let cost = pattern.len();
    'delta: for delta in 0..cost {
        for i in 0..line.len() {
            let char = line[i];
            let pattern_char = pattern[(delta + i) % cost];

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
