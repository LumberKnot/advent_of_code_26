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
        step += 1;
    }

    work_vec[(problem.start - 1)..(problem.start + problem.length - 1)]
        .iter()
        .join("")
}

/// Fold a position to where it was in previous step
///
/// # Arguments
///
/// - `string_lenght` (`u64`) - How long this string is
/// - `step` (`u64`) - What step produced it
/// - `from_pos` (`u64`) - position to fold
///
/// # Returns
///
/// - `u64` - Where the char at `from_pos` was copied from
///
/// # Examples
///
/// ```
///
/// let _ = fold();
/// ```
fn fold(string_lenght: u64, step: u64, from_pos: u64) -> u64 {
    if from_pos > string_lenght {
        panic!("At no point should I have a position ouside")
    }
    if from_pos <= string_lenght - step {
        println!("Fucked at step: {step}");
        from_pos
    } else {
        let diff = string_lenght - from_pos;
        step + diff
    }
}

///Solves using the smart method
///
/// Since we can calculate the length that a string is supposed to be after each step
/// we can map the position of each char back?
fn solve(problem: &Problem) -> String {
    let flat: u64 = problem.seed.len() as u64;

    let start: u64 = problem.start as u64;
    let end: u64 = (problem.start + problem.length) as u64;

    let mut pasword: Vec<u64> = (start..end).collect();

    assert!(pasword.len() == problem.length, "{pasword:?}");

    //string_lenght > (3 * problem.length) as u64 + flat
    let mut min_size: u64 = end;

    let mut loop_runs = 0;
    while min_size > flat {
        let root: u64 = (2 * min_size - 2 * flat).isqrt(); // Last step that was applied

        let step: u64 = if root * (root + 1) / 2 + flat < min_size {
            root + 1
        } else {
            root
        };

        println!("Last step: {step}");

        assert!((step * (step + 1) / 2 + flat >= min_size));
        assert!((step * (step - 1) / 2 + flat < min_size));

        let string_lenght = step * (step + 1) / 2 + flat; // How long the code is at this step

        pasword = pasword
            .iter()
            .map(|&pos| fold(string_lenght, step, pos))
            .collect();

        min_size = *pasword.iter().max().unwrap();

        println!(
            "Step: {step} -> string length: {string_lenght}\n{:?}",
            pasword
        );
        loop_runs += 1;
    }

    println!("Done after {loop_runs} iter");

    let ps: String = pasword
        .iter()
        .map(|&idx| problem.seed[(idx - 1) as usize])
        .collect();

    println!("ANSWER: {ps}");

    ps
}

fn main() {
    let problem_one = Problem {
        seed: vec!['c', 'd', 'n', 'b', 'h', 'r', 'v', 'q'],
        start: 1290,
        length: 16,
    };
    let problem_two = Problem {
        seed: vec!['c', 'd', 'n', 'b', 'h', 'r', 'v', 'q'],
        start: 1290 + 100000000000000,
        length: 16,
    };

    let solution_one = solve_naive(&problem_one);
    println!("One star: {}", solution_one);

    let solution_two = solve(&problem_two);
    println!("Two star: {}", solution_two);
}

#[test]
fn given_one() {
    let problem: Problem = Problem {
        seed: vec!['a', 'b', 'c', 'd', 'e'],
        start: 60,
        length: 8,
    };

    let naive_solution: String = solve_naive(&problem);
    let smart_solution: String = solve(&problem);

    assert_eq!(naive_solution, "dceacbed");
    assert_eq!(naive_solution, smart_solution);
}
#[test]
fn given_two() {
    let problem: Problem = Problem {
        seed: vec!['a', 'b', 'c', 'd', 'e'],
        start: 60 + 100000000000000,
        length: 8,
    };

    assert_eq!(solve(&problem), "edebcaac");
}

#[test]
fn test_fold() {
    // abcdea  # Lenght 6, step 1, 6->1
    // ^    ^
    assert_eq!(fold(6, 1, 6), 1);

    // abcdea  # Lenght 6, step 1, 5->5
    //     ^
    assert_eq!(fold(6, 1, 5), 5);
}
