use std::{
    collections::{HashMap, HashSet},
    fmt::Display,
    hash::Hash,
};

use crate::common::Puzzle;

pub struct Part2 {}
impl Puzzle for Part2 {
    fn get_day(&self) -> usize {
        3
    }
    fn get_part(&self) -> usize {
        2
    }

    fn solve(&self, puzzle: &str) -> u64 {
        let mut trees = Vec::with_capacity(puzzle.len());

        // find all trees (nodes)
        let mut y = 0;
        for line in puzzle.lines() {
            let mut x = 0;
            for char in line.chars() {
                if '#' == char {
                    let point = Point { x, y };
                    trees.push(point);
                }

                x += 1;
            }

            y += 1;
        }

        // find all edges
        let mut edges = HashMap::with_capacity(trees.len() * trees.len());
        for p1 in &trees {
            for p2 in &trees {
                if p1 == p2 {
                    continue;
                }

                let edge_vec: &mut Vec<Vector> = edges.entry(*p1).or_insert(Vec::new());
                edge_vec.push(Vector {
                    delta_x: p2.x - p1.x,
                    delta_y: p2.y - p1.y,
                });

                let edge_vec: &mut Vec<Vector> = edges.entry(*p2).or_insert(Vec::new());
                edge_vec.push(Vector {
                    delta_x: p1.x - p2.x,
                    delta_y: p1.y - p2.y,
                });
            }
        }

        // Because vectors are checked clockwise, Point+Vector is a unique identifier
        let mut p_v = HashSet::with_capacity(edges.len() / 4);

        // Search for squares
        let mut count: u64 = 0;
        for p1 in &trees {
            if p1.x == 140 || p1.y == 140 {
                continue;
            }

            let edges1 = edges.get(p1).expect("Tree 1 not found");
            'edges1: for edge1 in edges1 {
                // Because vectors are checked clockwise,
                // only vectors in right or right-bottom direction need to be checked
                if !(edge1.delta_x > 0 && edge1.delta_y >= 0) {
                    continue;
                }

                if p_v.contains(&(*p1, *edge1)) {
                    continue;
                }

                let p2 = Point {
                    x: p1.x + edge1.delta_x,
                    y: p1.y + edge1.delta_y,
                };

                let edges2 = edges.get(&p2).expect("Tree 2 not found");
                for edge2 in edges2 {
                    if !edge1.is_90deg_of(edge2) {
                        continue;
                    }

                    let p3 = Point {
                        x: p2.x + edge2.delta_x,
                        y: p2.y + edge2.delta_y,
                    };

                    let edges3 = edges.get(&p3).expect("Tree 3 not found");
                    for edge3 in edges3 {
                        if !edge2.is_90deg_of(edge3) {
                            continue;
                        }

                        let p4 = Point {
                            x: p3.x + edge3.delta_x,
                            y: p3.y + edge3.delta_y,
                        };

                        let edges4 = edges.get(&p4).expect("Tree 4 not found");
                        for edge4 in edges4 {
                            if !edge3.is_90deg_of(edge4) {
                                continue;
                            }

                            count += 1;
                            p_v.insert((*p1, *edge1));

                            continue 'edges1;
                        }
                    }
                }
            }
        }

        count
    }
}

struct Point {
    x: i16,
    y: i16,
}
impl PartialEq for Point {
    fn eq(&self, other: &Self) -> bool {
        self.x == other.x && self.y == other.y
    }
}
impl Eq for Point {}
impl Hash for Point {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.x.hash(state);
        self.y.hash(state);
    }
}
impl Clone for Point {
    fn clone(&self) -> Self {
        Self {
            x: self.x,
            y: self.y,
        }
    }
}
impl Copy for Point {}
impl Display for Point {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({},{})", self.x, self.y)
    }
}

struct Vector {
    delta_x: i16,
    delta_y: i16,
}
impl Vector {
    fn is_90deg_of(&self, other: &Self) -> bool {
        self.delta_x == other.delta_y && self.delta_y == other.delta_x * -1
    }
}
impl PartialEq for Vector {
    fn eq(&self, other: &Self) -> bool {
        self.delta_x == other.delta_x && self.delta_y == other.delta_y
    }
}
impl Eq for Vector {}
impl Hash for Vector {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.delta_x.hash(state);
        self.delta_y.hash(state);
    }
}
impl Clone for Vector {
    fn clone(&self) -> Self {
        Self {
            delta_x: self.delta_x,
            delta_y: self.delta_y,
        }
    }
}
impl Copy for Vector {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_part2() {
        let puzzle = Part2 {};

        let answer = puzzle.solve(
            "#...#
.....
.....
.....
#...#",
        );
        assert_eq!(1, answer);

        let answer = puzzle.solve(
            ".#...
....#
.....
#....
...#.",
        );
        assert_eq!(1, answer);

        let answer = puzzle.solve(
            "..#..
.....
#...#
.....
..#..",
        );
        assert_eq!(1, answer);

        let answer = puzzle.solve(
            "....#..
.......
#......
.......
......#
.......
..#....",
        );
        assert_eq!(1, answer);

        let answer = puzzle.solve(
            "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#",
        );
        assert_eq!(6, answer);

        let answer = puzzle.solve(
            "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..",
        );
        assert_eq!(6, answer);

        let answer = puzzle.solve(
            "#.###
.##.#
##.##
.#.#.
.##.#",
        );
        assert_eq!(5, answer);

        let answer = puzzle.solve(
            "#######
#######
#######
#######
#######
#######
#######",
        );
        assert_eq!(196, answer);
    }
}
