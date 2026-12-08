use itertools::Itertools;

struct Problem {
    seed: Vec<char>,
    start: usize,
    length: usize,
}

fn solve_naive(problem: &Problem) -> String {
    let min_size: usize = problem.start + problem.length;
    let mut work_vec: Vec<char> = problem.seed.clone();
    let mut step: usize = 0;

    while work_vec.len() < min_size {
        // apply a step
        for i in (step..=(2 * step)).rev() {
            work_vec.push(work_vec[i]);
        }
        // println!("{}", work_vec.iter().join(""));

        step += 1;
    }

    work_vec[(problem.start - 1)..(problem.start + problem.length - 1)]
        .iter()
        .join("")
}

fn main() {
    let problem = Problem {
        seed: vec!['c', 'd', 'n', 'b', 'h', 'r', 'v', 'q'],
        start: 1290,
        length: 16,
    };

    let solution = solve_naive(&problem);
    println!("{}", solution);

    let problem = Problem {
        seed: vec!['c', 'd', 'n', 'b', 'h', 'r', 'v', 'q'],
        start: 1290 + 100000000000000,
        length: 16,
    };

    let solution = solve_naive(&problem);
    println!("{}", solution);
}

#[test]
fn given() {
    let problem: Problem = Problem {
        seed: vec!['a', 'b', 'c', 'd', 'e'],
        start: 60,
        length: 8,
    };

    assert_eq!(solve_naive(&problem), "dceacbed");
}
