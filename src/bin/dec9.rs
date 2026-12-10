use std::{
    collections::{HashMap, VecDeque},
    vec,
};

use crate::reader::read_lines;
pub mod reader;

use itertools::Itertools;

/// Solving day 9
/// For the fist star I am going to try a method inspired by Minecraft's block updates
/// It it each updated 'block' sends an update to neighbours,
///     who themselves decide whether to update and spread update

// Pure directions
const UP: u8 = 0b0001;
const DOWN: u8 = 0b0010;
const LEFT: u8 = 0b0100;
const RIGHT: u8 = 0b1000;

// Actual options
const VPIPE: u8 = UP | DOWN; // |
const HPIPE: u8 = LEFT | RIGHT; // -

// Bends
const DR: u8 = DOWN | RIGHT; //  F
const DL: u8 = DOWN | LEFT; // 7
const UR: u8 = UP | RIGHT; //  L
const UL: u8 = UP | LEFT; // J

// Special
const DOT: u8 = 0b1111; // . All options still available
const OBS: u8 = 0; // # No options available

type Board = Vec<Vec<u8>>;
type PaddedBoard = Vec<Vec<u8>>;

fn translate(c: char) -> u8 {
    match c {
        '#' => OBS,
        '.' => DOT,
        '|' => VPIPE,
        '-' => HPIPE,
        'F' => DR,
        '7' => DL,
        'L' => UR,
        'J' => UL,
        _ => panic!(),
    }
}

fn _revtranslate(v: u8) -> char {
    match v {
        OBS => '#',
        DOT => '.',
        VPIPE => '|',
        HPIPE => '-',
        DR => 'F',
        DL => '7',
        UR => 'L',
        UL => 'J',
        _ => panic!(),
    }
}
fn _display(board: &PaddedBoard) {
    for row in board {
        println!("{}", row.iter().map(|&v| _revtranslate(v)).join(""));
    }
}

///Adds a line of # around the entire board
fn pad(board: Board) -> PaddedBoard {
    let height = board.len();
    let width = board[0].len();

    let mut padded: PaddedBoard = Vec::with_capacity(height + 2);

    // Push top row
    padded.push(vec![OBS; width + 2]);
    for row in board {
        let mut nrow: Vec<u8> = Vec::with_capacity(width + 2);
        nrow.push(OBS);
        nrow.extend(row.iter());
        nrow.push(OBS);

        padded.push(nrow);
    }

    // Push bottom row
    padded.push(vec![OBS; width + 2]);
    padded
}

fn score_board(board: &PaddedBoard) -> usize {
    let time_map: HashMap<u8, usize> = HashMap::from([
        (VPIPE, 2), //| Takes 2  microseconds to print.
        (HPIPE, 3), //- Takes 3  microseconds to print.
        (DR, 5),    //F Takes 5  microseconds to print.
        (DL, 7),    //7 Takes 7  microseconds to print.
        (UR, 11),   //L Takes 11 microseconds to print.
        (UL, 13),   //J Takes 13 microseconds to print.
        (OBS, 0),   //J Takes 13 microseconds to print.
        (DOT, 0),   //J Takes 13 microseconds to print.
    ]);
    let mut total = 0;
    for y in 1..(board.len() - 1) {
        // Factor of (y)
        for x in 1..(board[y].len() - 1) {
            // factor of (x)*1000
            let factor: usize = 1 + (y - 1) + 1000 * (x - 1);
            let score = time_map.get(&board[y][x]).unwrap();
            total += score * factor;
        }
    }

    total
}

///Performs a block update, returning Some(new_value) if it should change
fn block_update(board: &PaddedBoard, y: usize, x: usize) -> Option<u8> {
    let current: u8 = board[y][x];
    if current != DOT {
        None
    } else {
        // First check non dots

        // Check if block above has a down connection
        let up: u8 = if board[y - 1][x] == DOT {
            0
        } else {
            board[y - 1][x]
        } & DOWN;
        let down: u8 = if board[y + 1][x] == DOT {
            0
        } else {
            board[y + 1][x]
        } & UP;
        let left: u8 = if board[y][x - 1] == DOT {
            0
        } else {
            board[y][x - 1]
        } & RIGHT;
        let right: u8 = if board[y][x + 1] == DOT {
            0
        } else {
            board[y][x + 1]
        } & LEFT;

        let this: u8 = up | down | left | right;
        let nthis: u8 = (!this) & 0b1111; // For the bends
        let res = if this == VPIPE || this == HPIPE {
            Some(this)
        } else if nthis == UL || nthis == UR || nthis == DR || nthis == DL {
            Some(nthis)
        } else {
            None
        };

        res.or({
            let up: u8 = board[y - 1][x] & DOWN;
            let down: u8 = board[y + 1][x] & UP;
            let left: u8 = board[y][x - 1] & RIGHT;
            let right: u8 = board[y][x + 1] & LEFT;

            let this: u8 = up | down | left | right;
            let nthis: u8 = (!this) & 0b1111; // For the bends

            if this == VPIPE || this == HPIPE {
                Some(this)
            } else if nthis == UL || nthis == UR || nthis == DR || nthis == DL {
                Some(nthis)
            } else {
                None
            }
        })
    }

    /* LOOK HERE
    The issue is that I have assumed dots are equally strong as known.
    However, is a situation like this (zoomed in)
    # F . 7  <- this dot
    # . . .

        The marked dot has three possible directions in my code
        But it should know that it must connect to sides (-) since all traces MUST connect to two other
     */
}

///Solves all that are given from a map
fn solve_given(board: &PaddedBoard) -> PaddedBoard {
    let mut updates: VecDeque<(usize, usize)> = VecDeque::with_capacity(board.len() * 10);
    let mut board: Vec<Vec<u8>> = board.clone();

    let height: usize = board.len();
    let width: usize = board[0].len();

    let mut changes: usize = 0;

    // display(&board);

    // Do all once
    for y in 1..height - 1 {
        for x in 1..width - 1 {
            if let Some(new) = block_update(&board, y, x) {
                changes += 1;
                board[y][x] = new;
                // display(&board);
                //Send updates but only to block already passed, for redundancy only
                updates.push_back((y - 1, x));
                updates.push_back((y + 1, x));
                updates.push_back((y, x - 1));
                updates.push_back((y, x + 1));
            }
        }
    }

    println!("After innital updates I have changed: {}", changes);

    // Keep doing until update list is empty
    while !updates.is_empty() {
        let (y, x) = updates.pop_front().unwrap();
        if let Some(new) = block_update(&board, y, x) {
            changes += 1;
            board[y][x] = new;
            // Send updates to all neighbours
            updates.push_back((y - 1, x));
            updates.push_back((y + 1, x));
            updates.push_back((y, x - 1));
            updates.push_back((y, x + 1));
        }
    }
    println!("Total changes: {}", changes);

    board
}

fn main() {
    let board: PaddedBoard = pad(read_lines("./inputs/9.txt")
        .iter()
        .map(|line| line.chars().map(translate).collect())
        .collect());

    let solution = solve_given(&board);
    let score = score_board(&solution);
    println!("Score: {}", score);
}

#[test]
fn score_tester() {
    let small = vec![
        vec![DR, HPIPE, DL],     // F-7
        vec![VPIPE, OBS, VPIPE], // |#|
        vec![UR, HPIPE, UL],     // L-J
    ];

    assert_ne!(score_board(&small), 50104);
    let padded = pad(small);
    assert_eq!(score_board(&padded), 50104);

    let big: Vec<Vec<u8>> = vec![
        "F7F-.....7".chars().map(translate).collect(),
        "|||F..|L..".chars().map(translate).collect(),
        "..||FJL-..".chars().map(translate).collect(),
        "...LJF-..J".chars().map(translate).collect(),
        "L..7#L..-7".chars().map(translate).collect(),
        "F..JF-.F7|".chars().map(translate).collect(),
        "|F7#L..|||".chars().map(translate).collect(),
        "|||F...JLJ".chars().map(translate).collect(),
        "||||..---7".chars().map(translate).collect(),
        "LJLJL----J".chars().map(translate).collect(),
    ];

    assert_ne!(score_board(&big), 1853455);
    let padded = pad(big);
    assert_eq!(score_board(&padded), 1853455);
}

#[test]
fn solve_tester() {
    let input_map: PaddedBoard = pad(vec![
        "..........".chars().map(translate).collect(),
        ".|.F..|...".chars().map(translate).collect(),
        "..|....-..".chars().map(translate).collect(),
        "...L.F-..J".chars().map(translate).collect(),
        "L...#...-.".chars().map(translate).collect(),
        ".....-...|".chars().map(translate).collect(),
        "..7#L..|..".chars().map(translate).collect(),
        "|.........".chars().map(translate).collect(),
        "..||..-.-.".chars().map(translate).collect(),
        "..........".chars().map(translate).collect(),
    ]);
    let expected: PaddedBoard = pad(vec![
        "F7F-.....7".chars().map(translate).collect(),
        "|||F..|L..".chars().map(translate).collect(),
        "..||FJL-..".chars().map(translate).collect(),
        "...LJF-..J".chars().map(translate).collect(),
        "L..7#L..-7".chars().map(translate).collect(),
        "F..JF-.F7|".chars().map(translate).collect(),
        "|F7#L..|||".chars().map(translate).collect(),
        "|||F...JLJ".chars().map(translate).collect(),
        "||||..---7".chars().map(translate).collect(),
        "LJLJL----J".chars().map(translate).collect(),
    ]);

    let actual = solve_given(&input_map);

    // display(&input_map);
    // display(&actual);

    assert_eq!(actual, expected);
}
