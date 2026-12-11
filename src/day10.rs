use std::collections::HashMap;

use crate::common::Puzzle;

pub struct Part1 {}
impl Puzzle for Part1 {
    fn get_day(&self) -> usize {
        10
    }
    fn get_part(&self) -> usize {
        1
    }

    // too low 4124390400 -> wrong exit condition
    fn solve(&self, puzzle: &str) -> u64 {
        let mut result = 1;

        let mut region = Vec::new();
        for line in puzzle.lines() {
            if line.len() == 0 {
                result *= save_region(&region);
                region = Vec::new();
                continue;
            }

            let chars: Vec<_> = line.chars().collect();
            region.push(chars);
        }
        result *= save_region(&region);

        result
    }
}

fn save_region(region: &Vec<Vec<char>>) -> u64 {
    let mut result = 0;

    for y in 0..region.len() {
        for x in 0..region[y].len() {
            if region[y][x] != '@' {
                continue;
            }

            let mut visited = HashMap::new();
            let steps = save_robot(region, x, y, 0, &mut visited);
            result += steps;
        }
    }

    result
}

fn save_robot(
    region: &Vec<Vec<char>>,
    x: usize,
    y: usize,
    steps: u64,
    visited: &mut HashMap<(usize, usize), u64>,
) -> u64 {
    // Goal
    if region[y][x] == 'S' {
        return steps;
    }

    // Exit
    if steps > (region[y].len() * region.len()) as u64 {
        return steps;
    }

    let cached = visited.get(&(x, y)).unwrap_or(&steps);
    if *cached < steps {
        return u64::MAX;
    }

    if steps > 0 {
        visited.insert((x, y), steps);
    }

    let mut min = u64::MAX;
    for dir in vec![0, 1, 2, 3] {
        let x2;
        let y2;
        match dir {
            0 => {
                if y == 0 {
                    continue;
                }
                x2 = x;
                y2 = y - 1;
            }
            1 => {
                if x == region[y].len() {
                    continue;
                }
                x2 = x + 1;
                y2 = y;
            }
            2 => {
                if y == region.len() {
                    continue;
                }
                x2 = x;
                y2 = y + 1;
            }
            3 => {
                if x == 0 {
                    continue;
                }
                x2 = x - 1;
                y2 = y;
            }
            _ => continue,
        }

        if region[y2][x2] == '#' {
            continue;
        }

        let next = save_robot(region, x2, y2, steps + 1, visited);
        if next < min {
            min = next;
        }
    }

    min
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_part1() {
        let puzzle = Part1 {};

        let answer = puzzle.solve(
            "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################",
        );
        assert_eq!(48384, answer);
    }
}
