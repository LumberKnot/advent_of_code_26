use crate::{
    InfoLine::{BetweenRef, ExtendRef, Plain, RelativeRef},
    reader::read_lines,
};
use itertools::Itertools;
use regex::Regex;
use std::{collections::HashMap, vec};
pub mod reader;

type Cord = (isize, isize);

#[derive(Debug)]
enum InfoLine {
    Plain(usize, Cord),              // A is at 10606,13707
    RelativeRef(usize, usize, Cord), // B is +17,-161 from A
    BetweenRef(usize, usize, usize), // D is between E and B
    ExtendRef(usize, usize, usize),  //E is 2D-B (D is between E and B) (also for B)
}

impl InfoLine {
    fn maybe_new(line: &str, key_map: &HashMap<String, usize>) -> Option<InfoLine> {
        let id_regex = Regex::new("(?mu)^([A-Z]+) is (.*$)").unwrap();
        let plain_regex = Regex::new("(?mu)^at (\\d+),(\\d+)$").unwrap();
        let relative_regex =
            Regex::new("(?mu)([\\+\\-]\\d+),([\\+\\-]\\d+) from ([A-Z]+)").unwrap();
        let between_regex = Regex::new("(?mu)^between ([A-Z]+) and ([A-Z]+)$").unwrap();

        if let Some((Some(&from_location), info_str)) = id_regex
            .captures(line)
            .map(|caps| (key_map.get(&caps[1]), caps[2].to_owned()))
        {
            plain_regex
                .captures(&info_str)
                .map(|caps| {
                    let x = caps[1].parse::<isize>().unwrap();
                    let y = caps[2].parse::<isize>().unwrap();
                    Plain(from_location, (x, y))
                })
                .or(relative_regex.captures(&info_str).map(|caps| {
                    let dx = caps[1].parse::<isize>().unwrap();
                    let dy = caps[2].parse::<isize>().unwrap();
                    let to_location = key_map.get(&caps[3]).unwrap();
                    RelativeRef(from_location, *to_location, (dx, dy))
                }))
                .or(between_regex.captures(&info_str).map(|caps| {
                    let location_a = key_map.get(&caps[1]).unwrap();
                    let location_b = key_map.get(&caps[2]).unwrap();

                    BetweenRef(from_location, *location_a, *location_b)
                }))
        } else {
            None
        }
    }

    ///All implied transitions
    fn flips(&self) -> Vec<InfoLine> {
        match self {
            Plain(_, _) => Vec::with_capacity(0),
            RelativeRef(loc_a, loc_b, (dx, dy)) => vec![RelativeRef(*loc_b, *loc_a, (-dx, -dy))],
            BetweenRef(midle, e1, e2) => {
                vec![ExtendRef(*e1, *midle, *e2), ExtendRef(*e2, *midle, *e1)]
            }
            InfoLine::ExtendRef(_, _, _) => panic!(),
        }
    }
}

fn code_map(info_lines: &Vec<String>) -> HashMap<String, usize> {
    Regex::new("(?u)[A-Z]+")
        .unwrap()
        .captures_iter(&info_lines.join("\n"))
        .map(|c| c[0].to_owned())
        .unique()
        .enumerate()
        .map(|(id, code)| (code, id))
        .collect()
}

fn make_info_map(info_lines: Vec<String>) -> Vec<Vec<InfoLine>> {
    let mut info_map: Vec<Vec<InfoLine>> = Vec::new();
    let key_map: HashMap<String, usize> = code_map(&info_lines);

    let base: Vec<InfoLine> = info_lines
        .iter()
        .map(|line| InfoLine::maybe_new(line, &key_map).unwrap())
        .collect();

    let expanded: Vec<InfoLine> = base.iter().map(|line| line.flips()).flatten().collect();

    for line in base {
        info_map[line]
    }

    info_map
}

fn get_cords(id: &usize, info_map: &HashMap<usize, InfoLine>) -> Option<Cord> {
    info_map.get(id).and_then(|line| match line {
        Plain(_, cord) => Some(*cord),
        RelativeRef(_, location, (dx, dy)) => {
            get_cords(location, info_map).map(|(x, y)| (x + dx, y + dy))
        }
        BetweenRef(_, loc_a, loc_b) => get_cords(loc_a, info_map).and_then(|(x1, y1)| {
            get_cords(loc_b, info_map).map(|(x2, y2)| ((x1 + x2) / 2, (y1 + y2) / 2))
        }),
        InfoLine::ExtendRef(_, midle, edge) => get_cords(midle, info_map).and_then(|(mx, my)| {
            get_cords(edge, info_map).map(|(ex, ey)| (2 * mx - ex, 2 * my - ey))
        }),
    })
}
/*
fn fill_gaps(
    relations: HashMap<String, InfoLine>,
    known_cords: &mut HashMap<String, Option<Cord>>,
) {
    for (from, info) in relations
        .iter()
        .filter(|(from, _)| !known_cords.contains_key(*from))
    {
        println!("Flipping {from} {:?}", info);
        match info {
            Plain(_) => panic!("This should never be possible"),
            RelativeRef(to, cord) => {
                // let new_line : InfoLine =
            }
            BetweenRef(_, _) => todo!(),
        }
    }
} */
/*
fn notmain() {
    let info_lines: Vec<String> = read_lines("./inputs/7.txt");
    let info_map: HashMap<String, InfoLine> = info_lines
        .iter()
        .map(|line| {
            let (id, info) = extract_info(line);
            (id, InfoLine::maybe_new(&info).unwrap())
        })
        .collect();

    let all_named = get_uniq(info_lines);
    let know_cords: HashMap<String, Option<Cord>> = all_named
        .iter()
        .map(|id| (id.clone(), get_cords(id, &info_map)))
        .collect();

    println!("Shovel is at {:?}", get_cords("SHOVEL", &info_map));
    println!("X is at {:?}", get_cords("X", &info_map));
    println!(
        "Number unknown: {}/{}",
        know_cords.iter().filter(|(_, c)| c.is_none()).count(),
        all_named.len()
    );

    let mis: HashSet<&String> = all_named
        .iter()
        .filter(|id| !info_map.contains_key(*id))
        .collect();

    let triv_flip: usize = info_map
        .iter()
        .filter(|(_, v)| match v {
            Plain(_) => false,
            RelativeRef(to, _) => mis.contains(to),
            BetweenRef(_, _) => false,
        })
        .count();

    println!("\nNumber that never apear as first {}", mis.iter().count());
    println!("Of which are trivialy flippable: {}", triv_flip)
}
*/
fn main() {
    let info_lines: Vec<String> = read_lines("./inputs/7.txt");
    let info_map: HashMap<String, Vec<InfoLine>> = make_info_map(info_lines);
}

#[test]
fn one_star() {
    let info_lines: Vec<String> = vec![
        String::from("A is at 10606,13707"),
        String::from("B is +17,-161 from A"),
        String::from("C is -91,+60 from D"),
        String::from("E is at 10379,13888"),
        String::from("G is +0,-0 from H"),
        String::from("SHOVEL is between F and C"),
        String::from("F is at 9960,13817"),
        String::from("D is between E and B"),
    ];

    let _info_map: HashMap<String, Vec<InfoLine>> = make_info_map(info_lines);
}
