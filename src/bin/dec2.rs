use crate::reader::read_lines;
pub mod reader;

fn convert(code: &str) -> Vec<i32> {
    code.chars()
        .map(|c| match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!(),
        })
        .collect()
}

fn distance(code: Vec<i32>) -> i32 {
    let mut current_pos = 0; //Start at red
    let mut steps_taken = 0; //Requested output

    for next_pos in code {
        if next_pos > current_pos {
            //Equal is +6 steps
            steps_taken += next_pos - current_pos;
            // println!(
            //     "{} -> {} is {} steps ({})",
            //     current_pos,
            //     next_pos,
            //     next_pos - current_pos,
            //     steps_taken
            // );
        } else {
            steps_taken += (next_pos - current_pos) + 6;
            // println!(
            //     "{} -> {} is {} steps ({})",
            //     current_pos,
            //     next_pos,
            //     (next_pos - current_pos) + 6,
            //     steps_taken
            // );
        }
        current_pos = next_pos;
    }

    steps_taken
}

fn main() {
    let code = &read_lines("./inputs/2.txt")[0];
    // let code = "roygbvroygbvroygbv";

    let mut longest_code: Vec<i32> = convert(code)
        .iter()
        .map(|&i| if i == 0 { -6 } else { -i })
        .collect();
    longest_code.sort();

    longest_code = longest_code
        .iter()
        .map(|&i| if i == -6 { 0 } else { -i })
        .collect();

    println!("{:?}", longest_code);

    println!("{}", distance(longest_code));
}
