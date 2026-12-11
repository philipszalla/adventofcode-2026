use crate::common::Puzzle;

pub struct Part1 {}
impl Puzzle for Part1 {
    fn get_day(&self) -> usize {
        8
    }
    fn get_part(&self) -> usize {
        1
    }

    fn solve(&self, puzzle: &str) -> u64 {
        let password = get_password(puzzle, 0);
        println!("password: {}", password);

        0
    }
}

pub struct Part2 {}
impl Puzzle for Part2 {
    fn get_day(&self) -> usize {
        8
    }
    fn get_part(&self) -> usize {
        1
    }

    fn solve(&self, puzzle: &str) -> u64 {
        let password = get_password(puzzle, 100000000000000);
        println!("password: {}", password);

        0
    }
}

fn get_password(puzzle: &str, offset: usize) -> String {
    let (seed, start, length) = parse(puzzle);
    let start = offset + start;

    let mut phrase = String::from(seed);

    let mut n = 0usize;
    while phrase.len() < start + length {
        let step = &phrase[n..n + n + 1];
        let mut chars: Vec<_> = step.chars().collect();
        chars.reverse();

        for char in chars {
            phrase.push(char);
        }

        n += 1;
    }

    let password = String::from(&phrase[start - 1..start + length - 1]);

    password
}

fn parse(puzzle: &str) -> (&str, usize, usize) {
    let mut lines = puzzle.lines();
    let line = lines.next().unwrap();
    let seed = &line[6..];
    let line = lines.next().unwrap();
    let start: usize = line[16..].parse().unwrap();
    let line = lines.next().unwrap();
    let length: usize = line[17..].parse().unwrap();

    (seed, start, length)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_part1() {
        let password = get_password(
            "Seed: abcde
Password start: 60
Password length: 8",
            0,
        );
        assert_eq!("dceacbed", password);
    }

    #[test]
    fn example_part2() {
        let password = get_password(
            "Seed: abcde
Password start: 60
Password length: 8",
            100000000000000,
        );
        assert_eq!("edebcaac", password);
    }
}
