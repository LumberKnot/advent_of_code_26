use crate::reader::read_lines;
pub mod reader;

const RED: u8 = 1;
const ORANGE: u8 = 2;
const YELLOW: u8 = 4;
const GREEN: u8 = 8;
const BLUE: u8 = 16;
const VIOLET: u8 = 32;
const JOKER: u8 = 63;

fn to_bitmask(code: &str) -> Vec<u8> {
    code.chars()
        .map(|c| match c {
            'r' => RED as u8,
            'o' => ORANGE as u8,
            'y' => YELLOW as u8,
            'g' => GREEN as u8,
            'b' => BLUE as u8,
            'v' => VIOLET as u8,
            '?' => JOKER as u8,
            _ => panic!("Contained unhandled char"),
        })
        .collect()
}

fn fold_vec(bars: &Vec<u8>, folds: usize) -> bool {
    let mut local_bars = bars.clone();
    let flags_to_add = folds - (local_bars.len() % folds);
    local_bars.extend(vec![JOKER as u8; flags_to_add]);

    assert_eq!(local_bars.len() % folds, 0); // Number of operations
    let mut posible: Vec<u8> = vec![JOKER; folds];
    while local_bars.len() > 0 {
        for fold_place in 0..folds {
            posible[fold_place] &= local_bars.pop().unwrap(); // unwrap is always safe here
        }
    }

    posible.iter().all(|&d| d != 0)
}

fn find_minimum_big(code: &str) -> usize {
    let bitrep = to_bitmask(code);
    for folds in 1..code.len() {
        if fold_vec(&bitrep, folds) {
            return folds;
        }
    }

    code.len()
}

fn main() {
    let lines = read_lines("./inputs/4.txt");

    let one_star: usize = lines.iter().map(|code| find_minimum_big(code)).sum();
    let two_star: usize = find_minimum_big(&lines.join(""));
    println!("{one_star}");
    println!("{two_star}");
}

#[test]
fn one_star() {
    let codes: [String; 6] = [
        (String::from("rgbrgbrgbr")),
        (String::from("?rv")),
        (String::from("o??v???y")),
        (String::from("??bg?v??")),
        (String::from("??b?????")),
        (String::from("???")),
    ];

    let expected: [usize; 6] = [3, 2, 5, 4, 1, 1];

    let actual = codes.map(|code| find_minimum_big(&code));

    assert_eq!(expected, actual);
}

#[test]
fn two_star() {
    let code = "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r";
    assert_eq!(find_minimum_big(code), 16);
}
