// [*8] [oct] [0->9] [*7] [/2] [1->9] [bksp] [3] [2]

use std::collections::HashSet;

//[3] [2]
fn append(x: usize, n: usize) -> usize {
    (x * 10) + n
}

// [*8] [*7]
fn mul(x: usize, n: usize) -> usize {
    x * n
}

// [0->9] [1->9]
fn replace(x: usize, from: usize, to: usize) -> usize {
    if x == from {
        return to; // Sneaky little 0->B
    }
    let mut out = 0;
    let mut x_c = x.clone();
    let mut step = 1;

    while x_c > 0 {
        if x_c % 10 == from {
            out += to * step
        } else {
            out += (x_c % 10) * step
        }
        step *= 10;
        x_c /= 10;
    }

    out
}

//[/2]
fn div(x: usize, n: usize) -> usize {
    x / n
}

fn backspace(x: usize) -> usize {
    x / 10
}

fn oct(x: usize) -> usize {
    let mut x_c = x.clone();
    let mut out = 0;
    let mut step = 1;
    while x_c > 0 {
        out += (x_c % 8) * step;
        x_c /= 8;
        step *= 10;
    }

    out
}

fn apply_step(from: Vec<usize>, visited: &mut HashSet<usize>) -> Vec<usize> {
    let mut new: Vec<usize> = Vec::new();

    let functions: [Box<dyn Fn(usize) -> usize>; 9] = [
        Box::new(|x| mul(x, 8)),        // [*8]
        Box::new(|x| oct(x)),           // [oct]
        Box::new(|x| replace(x, 0, 9)), // [0->9]
        Box::new(|x| mul(x, 7)),        // [*7]
        Box::new(|x| div(x, 2)),        // [/2]
        Box::new(|x| replace(x, 1, 9)), // [1->9]
        Box::new(|x| backspace(x)),     // [bksp]
        Box::new(|x| append(x, 3)),     // [3]
        Box::new(|x| append(x, 2)),     // [2]
    ];

    // let functions: [Box<dyn Fn(usize) -> usize>; 6] = [
    //     Box::new(|x| append(x, 9)),     // [9]
    //     Box::new(|x| mul(x, 9)),        // [*9]
    //     Box::new(|x| div(x, 2)),        // [/2]
    //     Box::new(|x| replace(x, 1, 9)), // [1->9]
    //     Box::new(|x| oct(x)),           // [oct]
    //     Box::new(|x| backspace(x)),     // [bksp]
    // ];

    for x in from {
        for fun in &functions {
            let res = fun(x);
            if res < 10000 && !visited.contains(&res) {
                new.push(res);
                visited.insert(res);
            }
        }
    }
    new
}

fn apply_steps(steps: usize) -> usize {
    let mut visited: HashSet<usize> = HashSet::new();

    visited.insert(0);
    let mut to_visit: Vec<usize> = vec![0];

    for _ in 0..steps {
        to_visit = apply_step(to_visit.clone(), &mut visited);
        println!("{:?}", to_visit);
    }

    visited.iter().sum()
}

fn apply_all() -> usize {
    let mut visited: HashSet<usize> = HashSet::new();
    visited.insert(0);
    let mut to_visit: Vec<usize> = vec![0];

    while !to_visit.is_empty() {
        to_visit = apply_step(to_visit.clone(), &mut visited);
        println!("{:?}", to_visit);
    }

    visited.iter().sum()
}

fn main() {
    let res = apply_steps(3);
    let res2 = apply_all();
    println!("{res}");
    println!("{res2}");
}

#[test]
fn test_functions() {
    // Append test
    assert_eq!(append(0, 3), 3);
    assert_eq!(append(3, 3), 33);

    // Mul
    assert_eq!(mul(0, 11), 0);
    assert_eq!(mul(123, 11), 1353);

    //Div
    assert_eq!(div(118, 7), 16);
    assert_eq!(div(16, 7), 2);

    // Replace
    // [A->B]: When pressed, replaces all instances of A in the displ
    // ayed value with B. If the screen currently shows 101, pushing [1->8] would ch
    // ange the value to 808. If the screen currently shows 0, pushing [0->8] would change the v
    // alue to 8.

    assert_eq!(replace(101, 1, 8), 808);
    assert_eq!(replace(0, 0, 8), 8);

    // Oct
    assert_eq!(oct(123), 173);
    assert_eq!(oct(173), 255);

    // Backspace
    assert_eq!(backspace(26), 2);
    assert_eq!(backspace(2), 0);
}
