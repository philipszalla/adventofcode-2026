use std::{
    collections::{HashMap, VecDeque},
    time::Instant,
};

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

pub struct Part2 {}
impl Puzzle for Part2 {
    fn get_day(&self) -> usize {
        10
    }
    fn get_part(&self) -> usize {
        2
    }

    fn solve(&self, puzzle: &str) -> u64 {
        let mut regions = Vec::new();
        let mut region = Vec::new();
        for line in puzzle.lines() {
            if line.len() == 0 {
                regions.push(region);
                region = Vec::new();
                continue;
            }

            let chars: Vec<_> = line.chars().collect();
            region.push(chars);
        }
        regions.push(region);

        let mut result = 1;
        // let count = regions.len();
        // let (tx, rx) = mpsc::channel();

        for region in regions {
            // let tx1 = tx.clone();
            // thread::spawn(move || {
            let now = Instant::now();
            let res = save_region_broadcast(&region);
            let elapsed_time = now.elapsed();

            println!(
                "Duration: {}s {}ms {}µs {}ns",
                elapsed_time.as_secs(),
                elapsed_time.subsec_millis(),
                elapsed_time.subsec_micros() - (elapsed_time.subsec_millis() * 1_000),
                elapsed_time.subsec_nanos() - (elapsed_time.subsec_micros() * 1_000)
            );

            result *= res;
            //         tx1.send(res).unwrap();
            //     });
        }

        // for _ in 0..count {
        //     result *= rx.recv().unwrap();
        // }

        result
    }
}

// Part 1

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
            println!("steps {}", steps);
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

// Part2

fn save_region_broadcast(region: &Vec<Vec<char>>) -> u64 {
    let mut xr = 0u128;
    let mut yr = 0u128;
    let mut count = 0;
    for y in 0..region.len() {
        for x in 0..region[y].len() {
            if region[y][x] != '@' {
                continue;
            }

            xr |= (x as u128) << (8 * count);
            yr |= (y as u128) << (8 * count);
            count += 1;
        }
    }

    // for i in 0..count {
    //     let x = 127 & (xr >> (8 * i));
    //     let y = 127 & (yr >> (8 * i));
    //     println!("Robot {}: {},{}", i, x, y);
    // }

    let max = (region.len() - 2) * (region[0].len() - 2 - (count - 1)) / count;

    // let mut visited = HashMap::with_capacity(max * count);
    // let steps = save_robots(region, xr, yr, count, 0, 0, &mut visited, max);
    let steps;
    if count <= 2 {
        steps = save_robots_bfs_2(region, xr as u16, yr as u16, count);
    } else if count <= 4 {
        steps = save_robots_bfs_4(region, xr as u32, yr as u32, count);
    } else if count <= 8 {
        steps = save_robots_bfs_8(region, xr as u64, yr as u64, count);
    } else {
        steps = save_robots_bfs_16(region, xr, yr, count);
    }
    println!("count {} max {} steps {}", count, max, steps);

    steps
}

// fn save_robots(
//     region: &Vec<Vec<char>>,
//     xr: u128,
//     yr: u128,
//     count: usize,
//     steps: u64,
//     from_dir: u8,
//     visited: &mut HashMap<(u128, u128), u64>,
//     max: usize,
// ) -> u64 {
//     // Goal
//     let mut goal = true;
//     for i in 0..count {
//         let x = (127 & (xr >> (8 * i))) as usize;
//         let y = (127 & (yr >> (8 * i))) as usize;

//         if region[y][x] != 'S' {
//             goal = false;
//             break;
//         }
//     }
//     if goal {
//         return steps;
//     }

//     // Exit
//     if steps > max as u64 {
//         return u64::MAX;
//     }

//     // Loop
//     let cached = visited.get(&(xr, yr)).unwrap_or(&steps);
//     if *cached < steps {
//         return u64::MAX;
//     }

//     if steps > 0 {
//         visited.insert((xr, yr), steps);
//     }

//     // print_region(region, xr, yr, count);

//     let mut min = u64::MAX;
//     for dir in vec![0u8, 1, 2, 3] {
//         // Going back
//         if dir == from_dir {
//             continue;
//         }

//         let mut xr2 = xr;
//         let mut yr2 = yr;

//         for i in 0..count {
//             let mut x = 127 & (xr2 >> (8 * i));
//             let mut y = 127 & (yr2 >> (8 * i));

//             match dir {
//                 0 => {
//                     y -= 1;
//                 }
//                 1 => {
//                     x += 1;
//                 }
//                 2 => {
//                     y += 1;
//                 }
//                 3 => {
//                     x -= 1;
//                 }
//                 _ => continue,
//             }

//             if region[y as usize][x as usize] == '#' {
//                 continue;
//             }

//             // clear bits
//             xr2 &= !(127 << (8 * i));
//             yr2 &= !(127 << (8 * i));

//             // write new position
//             xr2 |= (x) << (8 * i);
//             yr2 |= (y) << (8 * i);
//         }

//         // nothing changed
//         if xr == xr2 && yr == yr2 {
//             continue;
//         }

//         let next = save_robots(
//             region,
//             xr2,
//             yr2,
//             count,
//             steps + 1,
//             (dir + 2) % 4,
//             visited,
//             max,
//         );
//         if next < min {
//             min = next;
//         }
//     }

//     min
// }

fn save_robots_bfs_2(region: &Vec<Vec<char>>, xr: u16, yr: u16, count: usize) -> u64 {
    let mut visited: HashMap<(u16, u16), u16> = HashMap::new();

    let mut possible = VecDeque::new();
    possible.push_back((xr, yr, 0u16));

    while possible.len() > 0 {
        let (xr, yr, steps) = possible.pop_front().unwrap();

        // Goal
        let mut goal = true;
        for i in 0..count {
            let x = (127 & (xr >> (8 * i))) as usize;
            let y = (127 & (yr >> (8 * i))) as usize;

            if region[y as usize][x as usize] != 'S' {
                goal = false;
                break;
            }
        }
        if goal {
            return steps as u64;
        }

        // Exit
        if steps > 1_000 {
            continue;
        }

        // Loop detection
        let cached = visited.get(&(xr, yr)).unwrap_or(&steps);
        if *cached < steps {
            continue;
        }

        if steps > 0 {
            visited.insert((xr, yr), steps);
        }

        // Check directions
        for dir in vec![0u8, 1, 2, 3] {
            let mut xr2 = xr;
            let mut yr2 = yr;

            for i in 0..count {
                let mut x = 127 & (xr2 >> (8 * i));
                let mut y = 127 & (yr2 >> (8 * i));

                match dir {
                    0 => {
                        y -= 1;
                    }
                    1 => {
                        x += 1;
                    }
                    2 => {
                        y += 1;
                    }
                    3 => {
                        x -= 1;
                    }
                    _ => continue,
                }

                if region[y as usize][x as usize] == '#' {
                    continue;
                }

                // clear bits
                xr2 &= !(127 << (8 * i));
                yr2 &= !(127 << (8 * i));

                // write new position
                xr2 |= (x) << (8 * i);
                yr2 |= (y) << (8 * i);
            }

            // nothing changed
            if xr == xr2 && yr == yr2 {
                continue;
            }

            possible.push_back((xr2, yr2, steps + 1));
        }
    }

    u64::MAX
}

fn save_robots_bfs_4(region: &Vec<Vec<char>>, xr: u32, yr: u32, count: usize) -> u64 {
    let mut visited: HashMap<(u32, u32), u16> = HashMap::new();

    let mut possible = VecDeque::new();
    possible.push_back((xr, yr, 0u16));

    while possible.len() > 0 {
        let (xr, yr, steps) = possible.pop_front().unwrap();

        // Goal
        let mut goal = true;
        for i in 0..count {
            let x = (127 & (xr >> (8 * i))) as usize;
            let y = (127 & (yr >> (8 * i))) as usize;

            if region[y as usize][x as usize] != 'S' {
                goal = false;
                break;
            }
        }
        if goal {
            return steps as u64;
        }

        // Exit
        if steps > 1_000 {
            continue;
        }

        // Loop detection
        let cached = visited.get(&(xr, yr)).unwrap_or(&steps);
        if *cached < steps {
            continue;
        }

        if steps > 0 {
            visited.insert((xr, yr), steps);
        }

        // Check directions
        for dir in vec![0u8, 1, 2, 3] {
            let mut xr2 = xr;
            let mut yr2 = yr;

            for i in 0..count {
                let mut x = 127 & (xr2 >> (8 * i));
                let mut y = 127 & (yr2 >> (8 * i));

                match dir {
                    0 => {
                        y -= 1;
                    }
                    1 => {
                        x += 1;
                    }
                    2 => {
                        y += 1;
                    }
                    3 => {
                        x -= 1;
                    }
                    _ => continue,
                }

                if region[y as usize][x as usize] == '#' {
                    continue;
                }

                // clear bits
                xr2 &= !(127 << (8 * i));
                yr2 &= !(127 << (8 * i));

                // write new position
                xr2 |= (x) << (8 * i);
                yr2 |= (y) << (8 * i);
            }

            // nothing changed
            if xr == xr2 && yr == yr2 {
                continue;
            }

            possible.push_back((xr2, yr2, steps + 1));
        }
    }

    u64::MAX
}

fn save_robots_bfs_8(region: &Vec<Vec<char>>, xr: u64, yr: u64, count: usize) -> u64 {
    let mut visited: HashMap<(u64, u64), u16> = HashMap::new();

    let mut possible = VecDeque::new();
    possible.push_back((xr, yr, 0u16));

    while possible.len() > 0 {
        let (xr, yr, steps) = possible.pop_front().unwrap();

        // Goal
        let mut goal = true;
        for i in 0..count {
            let x = (127 & (xr >> (8 * i))) as usize;
            let y = (127 & (yr >> (8 * i))) as usize;

            if region[y as usize][x as usize] != 'S' {
                goal = false;
                break;
            }
        }
        if goal {
            return steps as u64;
        }

        // Exit
        if steps > 1_000 {
            continue;
        }

        // Loop detection
        let cached = visited.get(&(xr, yr)).unwrap_or(&steps);
        if *cached < steps {
            continue;
        }

        if steps > 0 {
            visited.insert((xr, yr), steps);
        }

        // Check directions
        for dir in vec![0u8, 1, 2, 3] {
            let mut xr2 = xr;
            let mut yr2 = yr;

            for i in 0..count {
                let mut x = 127 & (xr2 >> (8 * i));
                let mut y = 127 & (yr2 >> (8 * i));

                match dir {
                    0 => {
                        y -= 1;
                    }
                    1 => {
                        x += 1;
                    }
                    2 => {
                        y += 1;
                    }
                    3 => {
                        x -= 1;
                    }
                    _ => continue,
                }

                if region[y as usize][x as usize] == '#' {
                    continue;
                }

                // clear bits
                xr2 &= !(127 << (8 * i));
                yr2 &= !(127 << (8 * i));

                // write new position
                xr2 |= (x) << (8 * i);
                yr2 |= (y) << (8 * i);
            }

            // nothing changed
            if xr == xr2 && yr == yr2 {
                continue;
            }

            possible.push_back((xr2, yr2, steps + 1));
        }
    }

    u64::MAX
}

fn save_robots_bfs_16(region: &Vec<Vec<char>>, xr: u128, yr: u128, count: usize) -> u64 {
    let mut visited: HashMap<(u128, u128), u16> = HashMap::new();

    let mut possible = VecDeque::new();
    possible.push_back((xr, yr, 0u16));

    while possible.len() > 0 {
        let (xr, yr, steps) = possible.pop_front().unwrap();

        // Goal
        let mut goal = true;
        for i in 0..count {
            let x = (127 & (xr >> (8 * i))) as usize;
            let y = (127 & (yr >> (8 * i))) as usize;

            if region[y as usize][x as usize] != 'S' {
                goal = false;
                break;
            }
        }
        if goal {
            return steps as u64;
        }

        // Exit
        if steps > 1_000 {
            continue;
        }

        // Loop detection
        let cached = visited.get(&(xr, yr)).unwrap_or(&steps);
        if *cached < steps {
            continue;
        }

        if steps > 0 {
            visited.insert((xr, yr), steps);
        }

        // Check directions
        for dir in vec![0u8, 1, 2, 3] {
            let mut xr2 = xr;
            let mut yr2 = yr;

            for i in 0..count {
                let mut x = 127 & (xr2 >> (8 * i));
                let mut y = 127 & (yr2 >> (8 * i));

                match dir {
                    0 => {
                        y -= 1;
                    }
                    1 => {
                        x += 1;
                    }
                    2 => {
                        y += 1;
                    }
                    3 => {
                        x -= 1;
                    }
                    _ => continue,
                }

                if region[y as usize][x as usize] == '#' {
                    continue;
                }

                // clear bits
                xr2 &= !(127 << (8 * i));
                yr2 &= !(127 << (8 * i));

                // write new position
                xr2 |= (x) << (8 * i);
                yr2 |= (y) << (8 * i);
            }

            // nothing changed
            if xr == xr2 && yr == yr2 {
                continue;
            }

            possible.push_back((xr2, yr2, steps + 1));
        }
    }

    u64::MAX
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

    #[test]
    fn example_part2() {
        let puzzle = Part2 {};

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
        assert_eq!(11424, answer);
    }
}
