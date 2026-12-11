use std::collections::{HashMap, HashSet};

use crate::common::Puzzle;

pub struct Part1 {}
impl Puzzle for Part1 {
    fn get_day(&self) -> usize {
        6
    }
    fn get_part(&self) -> usize {
        1
    }

    // 734 too high
    fn solve(&self, puzzle: &str) -> u64 {
        let mut nodes: HashMap<u16, HashSet<u16>> = HashMap::new();

        for line in puzzle.lines() {
            let dash = line.find('-').expect("No dash found");
            let start = &line[0..dash];

            let start: u16 = start.parse().expect("Unable to parse start");
            let start_edges = nodes.entry(start).or_insert(HashSet::new());

            let ends = dash + 1;
            let ends = &line[ends..];
            let end_strings = ends.split(',');
            let mut ends = Vec::new();

            for end in end_strings {
                let end: u16 = end.parse().expect("Unable to parse end");

                start_edges.insert(end);
                ends.push(end);
            }

            for end in ends {
                let end_edges = nodes.entry(end).or_insert(HashSet::new());

                end_edges.insert(start);
            }
        }

        // create map
        let count = nodes.len();
        let size = (count as f64).sqrt() as usize;

        let mut map = vec![0u16; count];
        let mut used = HashSet::with_capacity(count);

        let mut current = nodes
            .iter()
            .find(|(_, e)| e.len() == 2)
            .expect("Found no corner");

        // insert first corner
        map[0] = *current.0;
        used.insert(*current.0);

        // first row
        for x in 1..size {
            // println!("last inserted {}", current.0);

            for next in current.1 {
                // println!("Checking {}: ", next);

                // skip previous one
                if x > 1 && *next == map[x - 2] {
                    // println!("  -> previous");
                    continue;
                }

                let next = (next, nodes.get(next).expect("Unknown node"));

                // skip inner nodes
                if next.1.len() == 4 {
                    // println!("  -> inner");
                    continue;
                }

                // println!("  -> must be correct");

                current = next;
                break;
            }

            map[x] = *current.0;
            used.insert(*current.0);
        }

        // print_map(&map, size);

        // remaining rows
        for y in 1..size {
            for x in 0..size {
                // getting connections from above row
                let above_node = map[(y - 1) * size + x];
                // println!("above node {}", above_node);
                let connections = nodes.get(&above_node).expect("Unknown node");

                for next in connections {
                    // println!("Checking {}: ", next);

                    // skip previous one
                    if used.contains(next) {
                        // println!("  -> used");
                        continue;
                    }

                    // println!("-> must be right");

                    map[y * size + x] = *next;
                    used.insert(*next);
                    break;
                }
            }
        }

        // print_map(&map, size);

        let mid = size / 2;
        map[mid * size + mid] as u64
    }
}

// fn print_map(map: &Vec<u16>, size: usize) {
//     for y in 0..size {
//         for x in 0..size {
//             print!("{}", map[y * size + x]);
//             if x != size - 1 {
//                 print!("--")
//             }
//         }
//         print!("\n");
//         if y != size - 1 {
//             println!("{}|", "|  ".repeat(size - 1))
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
            "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3",
        );
        assert_eq!(6, answer);
    }
}
