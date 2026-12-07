use std::collections::{HashMap, HashSet};

use crate::common::Puzzle;

pub struct Part1 {}
impl Puzzle for Part1 {
    fn get_day(&self) -> usize {
        7
    }
    fn get_part(&self) -> usize {
        1
    }

    fn solve(&self, puzzle: &str) -> u64 {
        let shovel = solve(puzzle);
        println!("SHOVEL: {},{}", shovel.0, shovel.1);

        0
    }
}

fn solve(puzzle: &str) -> (i32, i32) {
    let mut points = HashMap::with_capacity(puzzle.lines().count());

    let mut lines: Vec<&str> = puzzle.lines().collect();
    let mut all_points = HashSet::with_capacity(lines.len());
    for line in &lines {
        let space = line.find(' ').expect("No space found");
        let name = &line[0..space];

        all_points.insert(name);
    }

    let mut i = 0usize;
    while lines.len() > 0 {
        if i >= lines.len() {
            i = 0;
        }

        let line = lines[i];

        let space = line.find(' ').expect("No space found");
        let name = &line[0..space];
        let line = &line[space + 4..]; // skip " is "

        // absolute
        if line.starts_with("a") {
            let line = &line[3..]; // skip "at "
            let comma = line.find(',').expect("No comma found");
            let x: i32 = line[0..comma].parse().expect("x is no number");
            let y: i32 = line[comma + 1..].parse().expect("y is no number");

            points.insert(name, (x, y));
            lines.remove(i);

            continue;
        }

        // relative
        if !line.starts_with("b") {
            let comma = line.find(',').expect("No comma found");
            let x: i32 = line[0..comma].parse().expect("x is no number");
            let space = line.find(' ').expect("No space found");
            let y: i32 = line[comma + 1..space].parse().expect("y is no number");

            let relative = &line[space + 6..];
            let relative = match points.get(relative) {
                Some(p) => p,
                None => {
                    if all_points.contains(relative) {
                        i += 1;
                    } else {
                        lines.remove(i);
                        all_points.remove(name);
                    }
                    continue;
                }
            };

            points.insert(name, (relative.0 + x, relative.1 + y));
            lines.remove(i);

            continue;
        }

        // between
        let line = &line[8..]; // skip "between "
        let space = line.find(' ').expect("No space found");
        let relative_a = &line[0..space];
        let relative_b = &line[space + 5..];

        let relative_a = match points.get(relative_a) {
            Some(p) => p,
            None => {
                if all_points.contains(relative_a) {
                    i += 1;
                } else {
                    lines.remove(i);
                    all_points.remove(name);
                }
                continue;
            }
        };
        let relative_b = match points.get(relative_b) {
            Some(p) => p,
            None => {
                if all_points.contains(relative_b) {
                    i += 1;
                } else {
                    lines.remove(i);
                    all_points.remove(name);
                }
                continue;
            }
        };

        let x = (relative_b.0 - relative_a.0) / 2 + relative_a.0;
        let y = (relative_b.1 - relative_a.1) / 2 + relative_a.1;

        points.insert(name, (x, y));
        lines.remove(i);
    }

    *points.get("SHOVEL").expect("No SHOVEL")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_part1() {
        let answer = solve(
            "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B",
        );
        assert_eq!((10185, 13797), answer);
    }
}
