use crate::common::Puzzle;

pub struct Part1 {}
impl Puzzle for Part1 {
    fn get_day(&self) -> usize {
        3
    }
    fn get_part(&self) -> usize {
        1
    }

    fn solve(&self, puzzle: &str) -> u64 {
        let lines: Vec<_> = puzzle.lines().collect();
        let h = lines.len();
        let w = lines[0].len();

        let mut y: usize = 0;
        let mut count: u64 = 0;
        for line in &lines {
            let mut x: usize = 0;
            for char in line.chars() {
                if h - 1 == y || '#' != char {
                    x += 1;
                    continue;
                }

                let mut steps: usize = 1;
                while (x + steps) < w && (y + steps) < h {
                    let next_line = lines.get(y + steps).expect("line out of range");
                    if Some('#') == line.chars().nth(x + steps)
                        && Some('#') == next_line.chars().nth(x)
                        && Some('#') == next_line.chars().nth(x + steps)
                    {
                        count += 1;
                    }
                    steps += 1;
                }

                x += 1;
            }

            y += 1;
        }

        count
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_part1() {
        let puzzle = Part1 {};

        let answer = puzzle.solve(
            "#...#
.....
.....
.....
#...#",
        );
        assert_eq!(1, answer);

        let answer = puzzle.solve(
            ".#..#
.....
.....
.#..#
.....",
        );
        assert_eq!(1, answer);

        let answer = puzzle.solve(
            ".....
.....
.##..
.##..
.....",
        );
        assert_eq!(1, answer);

        let answer = puzzle.solve(
            "#.###
.##.#
##.##
.#.#.
.##.#",
        );
        assert_eq!(1, answer);

        let answer = puzzle.solve(
            "#..#
.##.
.##.
#..#",
        );
        assert_eq!(2, answer);

        let answer = puzzle.solve(
            "#...#
.....
..#.#
.....
#.#.#",
        );
        assert_eq!(2, answer);

        let answer = puzzle.solve(
            "#...#..
.......
..#...#
.......
#...#..
.......
..#...#",
        );
        assert_eq!(2, answer);

        let answer = puzzle.solve(
            ".##..
.##.#
.....
#.##.
..##.",
        );
        assert_eq!(2, answer);

        let answer = puzzle.solve(
            "#.#.#
.....
#.#.#
.....
#.#.#",
        );
        assert_eq!(5, answer);

        let answer = puzzle.solve(
            "#####
#####
#####
#####
#####",
        );
        assert_eq!(30, answer);
    }
}
