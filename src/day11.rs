use crate::common::Puzzle;

pub struct Part1 {}
impl Puzzle for Part1 {
    fn get_day(&self) -> usize {
        11
    }
    fn get_part(&self) -> usize {
        1
    }

    fn solve(&self, puzzle: &str) -> u64 {
        let instructions = parse(puzzle);

        let mut acc = 2026;
        for instruction in instructions {
            match instruction.comp {
                1 => {
                    if acc >= instruction.cond {
                        continue;
                    }
                }
                2 => {
                    if acc <= instruction.cond {
                        continue;
                    }
                }
                _ => (),
            }

            if instruction.add {
                acc += instruction.arg;
            } else {
                acc = instruction.arg - acc;
            }
        }

        acc as u64
    }
}

fn parse(puzzle: &str) -> Vec<Instruction> {
    let mut instructions = Vec::with_capacity(puzzle.lines().count());

    for line in puzzle.lines() {
        if !line.starts_with("acc = ") {
            continue;
        }
        let line = &line[6..];

        let add;
        let arg;
        let offset;
        if line.starts_with("acc + ") {
            add = true;

            let line = &line[6..];
            arg = match line.find(" ") {
                Some(index) => {
                    offset = 6 + index;
                    &line[0..index]
                }
                _ => {
                    offset = 6;
                    &line[0..]
                }
            }
            .parse()
            .expect("Not a number");
        } else {
            add = false;

            let index = line.find(" ").expect("No space");
            arg = line[0..index].parse().expect("Not a number");
            offset = index + 6
        }

        let line = &line[offset..];
        let space = line.find(" ");
        let comp;
        let cond;
        if space != None {
            let index = space.unwrap();
            let line = &line[index + 8..];
            if line.chars().next().unwrap() == '<' {
                comp = 1;
            } else {
                comp = 2;
            }
            cond = line[2..].parse().unwrap();
        } else {
            comp = 0;
            cond = 0;
        }

        instructions.push(Instruction {
            arg,
            add,
            comp,
            cond,
        });
    }

    instructions
}

struct Instruction {
    arg: i64,
    add: bool, // true = acc + arg, false = arg - acc
    comp: u8,  // 0 = no condition, 1 = le, 2 = ge
    cond: i64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_part1() {
        let puzzle = Part1 {};

        let answer = puzzle.solve(
            "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359",
        );
        assert_eq!(3545, answer);
    }
}
