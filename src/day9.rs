use crate::common::Puzzle;

pub struct Part1 {}
impl Puzzle for Part1 {
    fn get_day(&self) -> usize {
        9
    }
    fn get_part(&self) -> usize {
        1
    }

    fn solve(&self, puzzle: &str) -> u64 {
        let (mut mainboard, width) = create_mainboard(puzzle);

        // print_mainboard(&mainboard, width);

        deduce(&mut mainboard, width);

        get_estimate(&mainboard, width)
    }
}

fn create_mainboard(puzzle: &str) -> (Vec<char>, usize) {
    let mut mainboard = Vec::with_capacity(puzzle.len());
    let width = puzzle.lines().next().unwrap().len();

    for line in puzzle.lines() {
        for char in line.chars() {
            mainboard.push(char);
        }
    }

    (mainboard, width)
}

fn deduce(mainboard: &mut Vec<char>, width: usize) {
    loop {
        let mut changed = false;

        'm: for i in 0..mainboard.len() {
            if mainboard[i] != '.' {
                continue;
            }

            let x = i % width;
            let y = i / width;

            let mut tile = '.';
            for replacement in vec!['|', '-', 'F', '7', 'L', 'J', '|', '-', 'F', '7', 'L'] {
                if !replacement_fits(mainboard, width, x, y, replacement) {
                    continue;
                }

                if tile != '.' && tile != replacement {
                    // println!("{},{}: possible {} and {}", x, y, tile, replacement);
                    continue 'm;
                }

                tile = replacement;
            }

            if tile == '.' {
                continue;
            }

            mainboard[i] = tile;
            changed = true;
        }

        if !changed {
            break;
            // } else {
            //     print_mainboard(&mainboard, width);
        }
    }
}

fn replacement_fits(
    mainboard: &Vec<char>,
    width: usize,
    x: usize,
    y: usize,
    replacement: char,
) -> bool {
    match replacement {
        '|' => {
            fits_top(mainboard, width, x, y, true)
                && fits_bottom(mainboard, width, x, y, true)
                && (!fits_left(mainboard, width, x, y, false)
                    && !fits_right(mainboard, width, x, y, false))
        }
        '-' => {
            fits_left(mainboard, width, x, y, true)
                && fits_right(mainboard, width, x, y, true)
                && (!fits_top(mainboard, width, x, y, false)
                    && !fits_bottom(mainboard, width, x, y, false))
        }
        'F' => {
            fits_right(mainboard, width, x, y, true)
                && fits_bottom(mainboard, width, x, y, true)
                && (!fits_top(mainboard, width, x, y, false)
                    && !fits_left(mainboard, width, x, y, false))
        }
        '7' => {
            fits_left(mainboard, width, x, y, true)
                && fits_bottom(mainboard, width, x, y, true)
                && (!fits_top(mainboard, width, x, y, false)
                    && !fits_right(mainboard, width, x, y, false))
        }
        'L' => {
            fits_right(mainboard, width, x, y, true)
                && fits_top(mainboard, width, x, y, true)
                && (!fits_left(mainboard, width, x, y, false)
                    && !fits_bottom(mainboard, width, x, y, false))
        }
        'J' => {
            fits_left(mainboard, width, x, y, true)
                && fits_top(mainboard, width, x, y, true)
                && (!fits_right(mainboard, width, x, y, false)
                    && !fits_bottom(mainboard, width, x, y, false))
        }
        _ => false,
    }
}

fn fits_top(mainboard: &Vec<char>, width: usize, x: usize, y: usize, or_dot: bool) -> bool {
    if y == 0 {
        return false;
    }

    let top = mainboard[x + (y - 1) * width];

    match top {
        '|' | 'F' | '7' => true,
        '.' => or_dot,
        _ => false,
    }
}
fn fits_bottom(mainboard: &Vec<char>, width: usize, x: usize, y: usize, or_dot: bool) -> bool {
    if y == width - 1 {
        return false;
    }

    let bottom = mainboard[x + (y + 1) * width];

    match bottom {
        '|' | 'L' | 'J' => true,
        '.' => or_dot,
        _ => false,
    }
}
fn fits_left(mainboard: &Vec<char>, width: usize, x: usize, y: usize, or_dot: bool) -> bool {
    if x == 0 {
        return false;
    }

    let left = mainboard[x - 1 + y * width];

    match left {
        '-' | 'F' | 'L' => true,
        '.' => or_dot,
        _ => false,
    }
}
fn fits_right(mainboard: &Vec<char>, width: usize, x: usize, y: usize, or_dot: bool) -> bool {
    if x == width - 1 {
        return false;
    }

    let right = mainboard[x + 1 + y * width];

    match right {
        '-' | '7' | 'J' => true,
        '.' => or_dot,
        _ => false,
    }
}

fn get_estimate(mainboard: &Vec<char>, width: usize) -> u64 {
    let mut estimate = 0u64;

    for i in 0..mainboard.len() {
        let x = i % width;
        let y = i / width;

        let base = match &mainboard[i] {
            '|' => 2u64,
            '-' => 3,
            'F' => 5,
            '7' => 7,
            'L' => 11,
            'J' => 13,
            _ => continue,
        };

        estimate += base * (1 + y + x * 1000) as u64;
    }

    estimate
}

// fn print_mainboard(mainboard: &Vec<char>, width: usize) {
//     println!("Mainboard:");
//     for i in 0..mainboard.len() {
//         print!("{}", mainboard[i]);

//         if (i + 1) % width == 0 {
//             println!()
//         }
//     }
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_part1() {
        let puzzle = Part1 {};

        let answer = puzzle.solve(
            "F-7
|#|
L-J",
        );
        assert_eq!(50104, answer);

        let answer = puzzle.solve(
            "...#..
......
F...F.
L..7..
......
...#..",
        );
        assert_eq!(290521, answer);

        let answer = puzzle.solve(
            "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........",
        );
        assert_eq!(1853455, answer);
    }
}
