use std::iter::zip;

use regex::Regex;

use crate::reader::read_lines;
use crate::{Condition::Greater, Condition::Lesser, Operation::Sub, Operation::Sum};
pub mod reader;

#[derive(Debug)]
enum Operation {
    Sum(isize), // Term: acc = acc + X
    Sub(isize), // Term: acc = X - acc
}

#[derive(Debug)]
enum Condition {
    Greater(isize), // ... if acc > Y
    Lesser(isize),  // ... if acc < Y
}

#[derive(Debug)]
struct Instruction {
    op: Operation,
    cond: Option<Condition>,
}

impl Instruction {
    fn from(line: &str) -> Self {
        let sum_regex: Regex = Regex::new("(?mu)acc = acc \\+ (-?\\d+)").unwrap();
        let sub_regex: Regex = Regex::new("(?mu)acc = (-?\\d+) - acc").unwrap();
        let greater_regex: Regex = Regex::new("(?mu)if acc > (-?\\d+)").unwrap();
        let lesser_regex: Regex = Regex::new("(?mu)if acc < (-?\\d+)").unwrap();

        let sum_maybe = sum_regex
            .captures(line)
            .and_then(|c| c[1].parse::<isize>().ok());
        let sub_maybe = sub_regex
            .captures(line)
            .and_then(|c| c[1].parse::<isize>().ok());

        let cond: Option<Condition> = greater_regex
            .captures(line)
            .and_then(|c| c[1].parse::<isize>().ok())
            .map(|comp| Greater(comp))
            .or(lesser_regex
                .captures(line)
                .and_then(|c| c[1].parse::<isize>().ok())
                .map(|comp| Lesser(comp)));

        match (sum_maybe, sub_maybe) {
            (Some(term), None) => Self {
                op: Sum(term),
                cond: cond,
            },
            (None, Some(term)) => Self {
                op: Sub(term),
                cond: cond,
            },
            _ => {
                println!("Could not parse {line}");
                panic!()
            }
        }
    }

    /// Performs one step
    ///
    /// *I'm very aware that this is not the most efficient but it's legible*
    fn step(&self, acc: isize) -> isize {
        // What the result would be, if the condition was met
        let res: isize = match self.op {
            Operation::Sum(other) => acc + other,
            Operation::Sub(other) => other - acc,
        };

        let cond_aproved: Option<bool> = self.cond.as_ref().map(|cond| match cond {
            Condition::Greater(other) => acc > *other,
            Condition::Lesser(other) => acc < *other,
        });

        //If condition is None, or Some(true) => res
        match cond_aproved {
            Some(false) => acc,
            _ => res,
        }
    }
}

fn execute(instructions: &Vec<Instruction>, start: isize) -> isize {
    let mut acc: isize = start.clone();
    for instruction in instructions {
        let res = instruction.step(acc);
        println!("Applying {:?} to {acc} -> {res}", instruction);
        acc = res;
    }

    acc
}

fn main() {
    let instructions: Vec<Instruction> = read_lines("./inputs/11.txt")
        .iter()
        .map(|line| Instruction::from(line))
        .collect();

    let res = execute(&instructions, 2026);
    println!("{}", res);
}

#[test]
fn given_solve() {
    let instructions: Vec<Instruction> = vec![
        Instruction {
            op: Sum(48),
            cond: Some(Lesser(460)),
        }, // acc = acc + 48 if acc < 460
        Instruction {
            op: Sub(1538),
            cond: None,
        }, // acc = 1538 - acc
        Instruction {
            op: Sub(2109),
            cond: Some(Greater(1055)),
        }, // acc = 2109 - acc if acc > 1055
        Instruction {
            op: Sum(513),
            cond: None,
        }, // acc = acc + 513
        Instruction {
            op: Sum(-8),
            cond: Some(Greater(1554)),
        }, // acc = acc + -8 if acc > 1554
        Instruction {
            op: Sub(3937),
            cond: None,
        }, // acc = 3937 - acc
        Instruction {
            op: Sub(4773),
            cond: Some(Greater(2385)),
        }, // acc = 4773 - acc if acc > 2385
        Instruction {
            op: Sum(1),
            cond: Some(Greater(2380)),
        }, // acc = acc + 1 if acc > 2380
        Instruction {
            op: Sub(4765),
            cond: Some(Lesser(2382)),
        }, // acc = 4765 - acc if acc < 2382
        Instruction {
            op: Sum(-1),
            cond: Some(Lesser(2384)),
        }, // acc = acc + -1 if acc < 2384
        Instruction {
            op: Sub(4769),
            cond: Some(Lesser(2385)),
        }, // acc = 4769 - acc if acc < 2385
        Instruction {
            op: Sum(-359),
            cond: None,
        }, // acc = acc + -359
    ];

    let result = execute(&instructions, 2026);
    assert_eq!(result, 3545);
}

#[test]
fn given_parse() {
    let lines: Vec<&str> = vec![
        "acc = acc + 48 if acc < 460",
        "acc = 1538 - acc",
        "acc = 2109 - acc if acc > 1055",
        "acc = acc + 513",
        "acc = acc + -8 if acc > 1554",
        "acc = 3937 - acc",
        "acc = 4773 - acc if acc > 2385",
        "acc = acc + 1 if acc > 2380",
        "acc = 4765 - acc if acc < 2382",
        "acc = acc + -1 if acc < 2384",
        "acc = 4769 - acc if acc < 2385",
        "acc = acc + -359",
    ];

    let instructions: Vec<Instruction> =
        lines.iter().map(|&line| Instruction::from(line)).collect();

    for (line, i) in zip(lines, instructions) {
        println!("{line} -> {:?}", i);
    }

    let line = "acc = -419468069444 - acc if acc < -206374620466";
    println!("{:?}", Instruction::from(line));
}
