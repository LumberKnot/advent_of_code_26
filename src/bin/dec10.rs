//paths (.), crystals (#), robots (@), and shelters (S)
use crate::reader::read_lines;
pub mod reader;
use std::collections::VecDeque;

/// Y and X
type Cord = (usize, usize);

///This is not safe but is within context
fn csum(cord: &Cord, delta: (isize, isize)) -> Cord {
    (
        (cord.0 as isize + delta.0) as usize,
        (cord.1 as isize + delta.1) as usize,
    )
}

/// A problem formulation
///
/// # Fields
///
/// - `paths` (`Vec<Vec<bool>>`) - What places are paths, or walls
/// - `robots` (`Vec<Cord>`) - Where the robots start
/// - `shelters` (`Vec<Cord>`) - Were the robots want to end
#[derive(Debug)]
struct Problem {
    paths: Vec<Vec<bool>>,
    robots: Vec<Cord>,
    shelters: Vec<Cord>,
}

impl Problem {
    fn from(lines: &[String]) -> Self {
        let height: usize = lines.len();
        let width: usize = lines[0].len();

        let mut paths: Vec<Vec<bool>> = Vec::with_capacity(height);
        let mut robots: Vec<Cord> = Vec::new();
        let mut shelters: Vec<Cord> = Vec::new();

        for (y, line) in lines.iter().enumerate() {
            let mut l_vec: Vec<bool> = Vec::with_capacity(width);
            for (x, c) in line.chars().enumerate() {
                match c {
                    '.' => l_vec.push(true),
                    '#' => l_vec.push(false),
                    '@' => {
                        robots.push((y, x));
                        l_vec.push(true);
                    }
                    'S' => {
                        shelters.push((y, x));
                        l_vec.push(true);
                    }

                    _ => panic!("Unreachable char {c}"),
                }
            }
            paths.push(l_vec);
        }

        Problem {
            paths,
            robots,
            shelters,
        }
    }
}

fn distances(paths: &Vec<Vec<bool>>, start: Cord) -> Vec<Vec<Option<usize>>> {
    let height: usize = paths.len();
    let width: usize = paths[0].len();
    let mut distances: Vec<Vec<Option<usize>>> = vec![vec![None; width]; height];

    // Up, down, left, right (remember y is first)
    let dirs = [(-1, 0), (1, 0), (0, -1), (0, 1)];

    let mut queue: VecDeque<Cord> = VecDeque::new();
    distances[start.0][start.1] = Some(0);
    queue.push_back(start);

    while !queue.is_empty() {
        let c: Cord = queue.pop_front().unwrap();
        let next: usize = distances[c.0][c.1].unwrap() + 1; // This should never panic
        for delta in dirs {
            let nc = csum(&c, delta);
            // Checks
            if !paths[nc.0][nc.1] {
                // is not a path
                continue;
            }
            if let Some(val) = distances[nc.0][nc.1]
                && val < next
            {
                // If it has a value that is less than we would write then skip
                continue;
            }

            // Else, no value or too large
            distances[nc.0][nc.1] = Some(next);
            queue.push_back(nc);
        }
    }

    distances
}

fn parse_multi(lines: Vec<String>) -> Vec<Problem> {
    let mut out: Vec<Problem> = Vec::new();

    let mut split: usize = 0;

    for (i, line) in lines.iter().enumerate() {
        if line.is_empty() {
            // Reached split
            out.push(Problem::from(&(lines[split..i])));
            split = i + 1;
        }
    }

    out.push(Problem::from(&(lines[split..])));

    out
}

fn shortest_instructions(problem: &Problem) -> usize {
    let mut tot: usize = 0;
    for robot_start in problem.robots.clone() {
        let distance_map: Vec<Vec<Option<usize>>> = distances(&problem.paths, robot_start);
        let shelter_distaces: Vec<Option<usize>> = problem
            .shelters
            .iter()
            .map(|&(y, x)| distance_map[y][x])
            .collect();

        // Check that every has only one or else we deal with that later
        assert!(shelter_distaces.iter().filter(|opt| opt.is_some()).count() == 1);

        tot += shelter_distaces.iter().find_map(|&opt| opt).unwrap();
    }

    tot
}

fn main() {
    let lines = read_lines("./inputs/10.txt");
    let problems = parse_multi(lines);

    let prod: usize = problems
        .iter()
        .map(|problem| shortest_instructions(problem))
        .product();

    println!("Product: {}", prod);
}

#[test]
fn given() {
    let raw: Vec<String> = vec![
        String::from("###################"),
        String::from("#@#...#@....#@....#"),
        String::from("#.#.#.#.###.#.#####"),
        String::from("#...#.#.#.#.#.#...#"),
        String::from("#.#####.#.#.#.#.#.#"),
        String::from("#....S#...#S#...#S#"),
        String::from("###################"),
    ];

    let prob = Problem::from(&raw);

    shortest_instructions(&prob);
}

#[test]
fn parse_test() {
    let lines: Vec<String> = vec![
        String::from("###################"),
        String::from("#@#...#@....#@....#"),
        String::from("#.#.#.#.###.#.#####"),
        String::from("#...#.#.#.#.#.#...#"),
        String::from("#.#####.#.#.#.#.#.#"),
        String::from("#....S#...#S#...#S#"),
        String::from("###################"),
        String::from(""),
        String::from("#########################"),
        String::from("#@..#.#@....#@..#.#@....#"),
        String::from("#.###.#.#####.#.#.#####.#"),
        String::from("#.....#.#...#.#.#.#.#...#"),
        String::from("#####.#.#.###.###.#.#.###"),
        String::from("#....S#....S#....S#....S#"),
        String::from("#########################"),
        String::from(""),
        String::from("#########################"),
        String::from("#@..#...#@....#.#@......#"),
        String::from("#.#.#.#.#.#####.#.#.#####"),
        String::from("#.#...#.#.#.....#.#.....#"),
        String::from("#.#######.#.###.#.#####.#"),
        String::from("#...#...#.#...#.#.#...#.#"),
        String::from("#.#.#.###.###.#.#.###.#.#"),
        String::from("#.#....S#.....#S#...#..S#"),
        String::from("#########################"),
    ];

    let problems: Vec<Problem> = parse_multi(lines);
    let prod: usize = problems
        .iter()
        .map(|problem| shortest_instructions(problem))
        .product();

    println!("Product: {}", prod);
}
