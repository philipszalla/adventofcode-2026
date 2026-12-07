use std::collections::HashSet;

use crate::common::Puzzle;

pub struct Part1 {}
impl Puzzle for Part1 {
    fn get_day(&self) -> usize {
        5
    }
    fn get_part(&self) -> usize {
        1
    }

    fn solve(&self, puzzle: &str) -> u64 {
        let buttons = get_buttons(puzzle);

        let mut results = HashSet::with_capacity(buttons.len().pow(3));
        results.insert(0);
        for _ in 0..3 {
            let bases = results.clone();

            for basis in bases {
                for b in &buttons {
                    let new = match b.operation {
                        Operation::Append => basis * 10 + b.arg,
                        Operation::Multiply => basis * b.arg,
                        Operation::Divide => basis / b.arg,
                        Operation::Replace => basis
                            .to_string()
                            .replace(b.search, b.replace)
                            .parse()
                            .expect("Unable to parse replaceds"),
                        Operation::Octal => {
                            format!("{basis:o}").parse().expect("Unable to parse octal")
                        }
                        Operation::Backspace => basis / 10,
                    };

                    results.insert(new);
                }
            }
        }

        results.iter().sum()
    }
}

pub struct Part2 {}
impl Puzzle for Part2 {
    fn get_day(&self) -> usize {
        5
    }
    fn get_part(&self) -> usize {
        2
    }

    fn solve(&self, puzzle: &str) -> u64 {
        let buttons = get_buttons(puzzle);

        let mut results = HashSet::with_capacity(buttons.len().pow(3));
        results.insert(0);

        let mut counter = 0;
        loop {
            let bases = results.clone();

            let mut changed = false;

            for basis in bases {
                for b in &buttons {
                    let new = match b.operation {
                        Operation::Append => basis * 10 + b.arg,
                        Operation::Multiply => basis * b.arg,
                        Operation::Divide => basis / b.arg,
                        Operation::Replace => basis
                            .to_string()
                            .replace(b.search, b.replace)
                            .parse()
                            .expect("Unable to parse replaceds"),
                        Operation::Octal => {
                            format!("{basis:o}").parse().expect("Unable to parse octal")
                        }
                        Operation::Backspace => basis / 10,
                    };

                    if new < 10_000 {
                        if results.insert(new) {
                            changed = true;
                        }
                    }
                }
            }

            counter += 1;
            println!("loop {}: {}", counter, results.len());

            if !changed {
                break;
            }
        }

        results.iter().sum()
    }
}

fn get_buttons(puzzle: &str) -> Vec<Button<'_>> {
    let mut buttons = Vec::new();
    for button_code in puzzle.split(" ") {
        if button_code == "[oct]" {
            buttons.push(Button {
                operation: Operation::Octal,
                arg: 0,
                search: "",
                replace: "",
            });
        } else if button_code == "[bksp]" {
            buttons.push(Button {
                operation: Operation::Backspace,
                arg: 0,
                search: "",
                replace: "",
            });
        } else if button_code.starts_with("[*") {
            buttons.push(Button {
                operation: Operation::Multiply,
                arg: get_number(button_code, 2),
                search: "",
                replace: "",
            });
        } else if button_code.starts_with("[/") {
            buttons.push(Button {
                operation: Operation::Divide,
                arg: get_number(button_code, 2),
                search: "",
                replace: "",
            });
        } else if button_code.contains("->") {
            let search = button_code
                .chars()
                .nth(1)
                .expect("Index out of bound")
                .to_string();
            let replace = button_code
                .chars()
                .nth(4)
                .expect("Index out of bound")
                .to_string();
            buttons.push(Button {
                operation: Operation::Replace,
                arg: 0,
                search: search.leak(),
                replace: replace.leak(),
            });
        } else {
            buttons.push(Button {
                operation: Operation::Append,
                arg: get_number(button_code, 1),
                search: "",
                replace: "",
            });
        }
    }

    buttons
}

fn get_number(code: &str, index: usize) -> u64 {
    let char = code.chars().nth(index).expect("Index out of bound");
    char.to_string().parse().expect("Unable to parse char")
}

enum Operation {
    Append,
    Multiply,
    Divide,
    Replace,
    Octal,
    Backspace,
}

struct Button<'a> {
    operation: Operation,
    arg: u64,
    search: &'a str,
    replace: &'a str,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_part1() {
        let puzzle = Part1 {};

        let answer = puzzle.solve("[9] [*9] [/2] [1->9] [oct] [bksp]");
        assert_eq!(4268, answer);
    }

    #[test]
    fn example_part2() {
        let puzzle = Part2 {};

        let answer = puzzle.solve("[9] [*9] [/2] [1->9] [oct] [bksp]");
        assert_eq!(35332647, answer);
    }
}
