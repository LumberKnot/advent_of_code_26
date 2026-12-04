use crate::reader::read_lines;
pub mod reader;

const SIZE: usize = 6; // how much to scale
const RED: u64 = 1;
const ORANGE: u64 = 2;
const YELLOW: u64 = 4;
const GREEN: u64 = 8;
const BLUE: u64 = 16;
const VIOLET: u64 = 32;
const JOKER: u64 = 63;

#[derive(Debug)]
struct Bacode {
    code: String,
    count: u8,
    bitrepr: u64,
}

impl Bacode {
    fn new(code: String) -> Self {
        let count: u8 = code.len() as u8;
        let mut bitrepr: u64 = 0;

        for c in code.chars() {
            let char_rep: u64 = match c {
                'r' => RED,
                'o' => ORANGE,
                'y' => YELLOW,
                'g' => GREEN,
                'b' => BLUE,
                'v' => VIOLET,
                '?' => JOKER,
                _ => panic!("Contained unhandled char"),
            };

            bitrepr <<= SIZE;
            bitrepr |= char_rep
        }

        Self {
            code,
            count,
            bitrepr,
        }
    }
}

fn fold(barcode: &Bacode, fold_size: usize) -> u64 {
    let mask: u64 = (1 << (fold_size * SIZE)) - 1; // To keep within size of fold
    let remainder: usize = barcode.count as usize % fold_size; // To ensure correct folds
    let mut repr: u64 = barcode.bitrepr.clone();
    let mut folded_rep: u64 = mask;

    // println!("Original rep\n{:064b}\n", repr);

    // First nonaligned ones
    if remainder != 0 {
        let small_mask: u64 = (1 << (remainder * SIZE)) - 1;
        let mut repr_rem: u64 = repr & small_mask;
        repr >>= remainder * SIZE;
        for _ in remainder..fold_size {
            repr_rem <<= SIZE;
            repr_rem |= JOKER;
        }
        folded_rep = repr_rem;
        // println!("Rem\n{:030b}\n", repr_rem);
    }

    // Normal ones
    while repr > 0 {
        // println!(
        //     "{:030b}\n{:030b}\n          ----------",
        //     folded_rep,
        //     repr & mask,
        // );
        folded_rep &= repr & mask;
        repr >>= fold_size * SIZE;
    }

    // println!("RESULT\n{:030b}", folded_rep);

    folded_rep
}

fn find_minimum_input(barcode: &Bacode) -> usize {
    for fold_size in 1..(barcode.count as usize) {
        let mut fold_res: u64 = fold(barcode, fold_size);
        // If fold res is nonzero at each band
        let mut non_zero: usize = 0;
        for _ in 0..fold_size {
            if fold_res & JOKER != 0 {
                non_zero += 1;
            }
            fold_res = fold_res >> SIZE;
        }
        if non_zero == fold_size {
            return fold_size;
        }
    }

    barcode.count as usize
}

fn main() {
    let lines = read_lines("./inputs/4.txt");

    let total: usize = lines
        .iter()
        .map(|c| Bacode::new(c.clone()))
        .map(|b| find_minimum_input(&b))
        .sum();
    println!("{total}");
}

#[test]
fn one_star() {
    let codes: [Bacode; 6] = [
        Bacode::new(String::from("rgbrgbrgbr")), // Changed this cuz I have a limit of u64
        Bacode::new(String::from("?rv")),
        Bacode::new(String::from("o??v???y")),
        Bacode::new(String::from("??bg?v??")),
        Bacode::new(String::from("??b?????")),
        Bacode::new(String::from("???")),
    ];

    let expected: [usize; 6] = [3, 2, 5, 4, 1, 1];

    let actual = codes.map(|b| find_minimum_input(&b));

    assert_eq!(expected, actual);
}
