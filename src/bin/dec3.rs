use std::{
    cmp::max,
    ops::{Add, Sub},
};

use crate::reader::read_lines;
pub mod reader;

const TREE: char = '#';

/// Technically unnecessary helper function
///
/// _One could look up inside the map directly_
fn to_bool(map: &Vec<String>) -> Vec<Vec<bool>> {
    map.iter()
        .map(|line| {
            line.chars()
                .map(|c| if c == TREE { true } else { false })
                .collect()
        })
        .collect()
}

fn count_squares(map: &Vec<String>) -> usize {
    let n = map.len();
    assert_eq!(n, map[0].len()); // Safety

    let tree_map: Vec<Vec<bool>> = to_bool(map);
    let mut square_count: usize = 0;
    for y in 0..(n - 1) {
        for x in 0..(n - 1) {
            if tree_map[y][x] {
                // Check if this tree is upper left corner of a square
                let max_delta = n - max(x, y);
                for delta in 1..max_delta {
                    if tree_map[y][x + delta] // Top right
                        && tree_map[y + delta][x] // Bottom left
                        && tree_map[y + delta][x + delta]
                    // Bottom right
                    {
                        square_count += 1;
                    }
                }
            }
        }
    }

    square_count
}

struct Point {
    x: isize,
    y: isize,
}

impl Point {
    fn new(x: isize, y: isize) -> Self {
        Self { x, y }
    }

    fn within_bounds(&self, map_size: usize) -> bool {
        let map_size: isize = map_size as isize;
        self.x >= 0 && self.x < map_size && self.y >= 0 && self.y < map_size
    }
}
type Vec2 = Point;

impl Sub for &Point {
    type Output = Point;

    fn sub(self, rhs: Self) -> Self::Output {
        Point {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}
impl Add for &Point {
    type Output = Point;

    fn add(self, rhs: Self) -> Self::Output {
        Point {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

/// Counts all squares regardless of orientation
///
///
/// Uses the identity that given two points A and B we can create the vector ```v = B-A```.
/// A vector u, u ⟂ v can be formed and A+u, B+u checked if they are a tree
/// Since it has to be a square we know |v| = |u| =>
/// ``` u = if v_x > 0 {(-y_v, x_v)} else {(y_v, -x_v)}```
/// (the other option is discarded as we only look downwards)
/// (Also needs a check to ensure (A+u).y >= B.y)
///
/// ## Complexity
/// I belive this to be O(n²)
///
/// # Arguments
///
/// - `map` (`&Vec<String>`) - The tree map
///
/// # Returns
///
/// - `usize` - Count of squares
fn count_all_squares(map: &Vec<String>) -> usize {
    let n = map.len();
    assert_eq!(n, map[0].len()); // Safety

    let tree_map: Vec<Vec<bool>> = to_bool(map);

    let mut square_count: usize = 0;
    for ya in 0..n {
        for xa in 0..n {
            if !tree_map[ya][xa] {
                continue; // Skip all that do not start in a tree
            }
            let a: Point = Point::new(xa as isize, ya as isize);

            for yb in ya..n {
                for xb in 0..n {
                    if (ya == yb && xb <= xa) || !tree_map[yb][xb] {
                        continue; // Only "future" points
                    }
                    let b = Point::new(xb as isize, yb as isize);
                    let v: Vec2 = &b - &a;
                    let u: Vec2 = if v.x > 0 {
                        Point::new(-v.y, v.x)
                    } else {
                        Point::new(v.y, -v.x)
                    };
                    let c: Point = &a + &u;
                    let d: Point = &b + &u;

                    // Avoid duplicates
                    if c.y < b.y || (c.y == b.y && c.x < b.x) {
                        continue;
                    }

                    if c.within_bounds(n)
                        && d.within_bounds(n)
                        && tree_map[c.y as usize][c.x as usize]
                        && tree_map[d.y as usize][d.x as usize]
                    {
                        square_count += 1;
                    }
                }
            }
        }
    }

    square_count
}

fn main() {
    let map = read_lines("./inputs/3.txt");
    println!("{}", count_squares(&map));
    println!("{}", count_all_squares(&map))
}

#[test]
fn first_star() {
    let example: Vec<String> = vec![
        String::from("#...#"),
        String::from("....."),
        String::from("....."),
        String::from("....."),
        String::from("#...#"),
    ];
    assert_eq!(count_squares(&example), 1);

    let example = vec![
        String::from(".#..#"),
        String::from("....."),
        String::from("....."),
        String::from(".#..#"),
        String::from("....."),
    ];

    assert_eq!(count_squares(&example), 1);
    let example = vec![
        String::from("....."),
        String::from("....."),
        String::from(".##.."),
        String::from(".##.."),
        String::from("....."),
    ];
    assert_eq!(count_squares(&example), 1);

    let example = vec![
        String::from("#...#.."),
        String::from("......."),
        String::from("..#...#"),
        String::from("......."),
        String::from("#...#.."),
        String::from("......."),
        String::from("..#...#"),
    ];
    assert_eq!(count_squares(&example), 2);

    let example = vec![
        String::from("#####"),
        String::from("#####"),
        String::from("#####"),
        String::from("#####"),
        String::from("#####"),
    ];
    assert_eq!(count_squares(&example), 30);
}

#[test]
fn second_star() {
    let example: Vec<String> = vec![
        String::from("..#...."),
        String::from("....#.."),
        String::from(".#....#"),
        String::from("...#..."),
        String::from("#....#."),
        String::from("..#...."),
        String::from("....#.."),
    ];
    assert_eq!(count_all_squares(&example), 6);

    let example: Vec<String> = vec![
        String::from("#######"),
        String::from("#######"),
        String::from("#######"),
        String::from("#######"),
        String::from("#######"),
        String::from("#######"),
        String::from("#######"),
    ];
    assert_eq!(count_all_squares(&example), 196);
}
