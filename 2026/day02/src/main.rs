use std::env;
use std::fs::File;
use std::io::prelude::*;
use std::path::Path;

use std::collections::HashMap;

fn get_input() -> Vec<char> {
    let args: Vec<String> = env::args().collect();

    let path = Path::new(&args[1]);
    let display = path.display();

    let mut file = match File::open(&path) {
        Err(err) => panic!("Couldn't open {}: {}", display, err),
        Ok(file) => file,
    };

    let mut s = String::new();
    match file.read_to_string(&mut s) {
        Err(err) => panic!("Couldn't read {}: {}", display, err),
        Ok(_) => (),
    }

    s.split("\n")
        .filter(|s| s.len() != 0)
        .map(|s| s.to_string())
        .map(|s| s.chars().collect::<Vec<char>>())
        .collect::<Vec<Vec<char>>>()
        .get(0)
        .unwrap()
        .to_vec()
}

fn calc_distance(current: i64, next: i64) -> i64 {
    let value = next - current;
    if value <= 0 {
        return value + 6;
    } else {
        return value;
    }
}

fn pos_mod(a: i64, b: i64) -> i64 {
    return ((a % b) + b) % b;
}

fn part1(input: &Vec<char>) -> i64 {
    let mapping = HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);

    input
        .iter()
        .fold((0, 0), |(current, distance), c| {
            let value = mapping.get(c).unwrap();
            (*value, distance + calc_distance(current, *value))
        })
        .1

    // for c in input.iter() {
    //     let value = mapping.get(c).unwrap();
    //
    //     total_distance += calc_distance(current_position, *value);
    //     current_position = *value;
    // }
    //
    // total_distance
}

fn part2(input: &Vec<char>) -> i64 {
    let mut counts = HashMap::new();

    let score_to_char = HashMap::from([(0, 'r'), (1, 'o'), (2, 'y'), (3, 'g'), (4, 'b'), (5, 'v')]);

    for c in input.iter() {
        if counts.contains_key(c) {
            counts.insert(c, counts.get(c).unwrap() + 1);
        } else {
            counts.insert(c, 1);
        }
    }

    let mut current_position = 0;
    let mut total_distance = 0;

    let mut chars = Vec::new();

    loop {
        let mut empty = true;
        for i in 0..6 {
            let new_position = pos_mod(current_position - i, 6);
            let c = score_to_char.get(&new_position).unwrap();
            if let Some(d) = counts.get(&c) {
                if *d > 0 {
                    total_distance += calc_distance(current_position, new_position);
                    current_position = new_position;
                    chars.push(*c);
                    counts.insert(c, d - 1);
                    empty = false;
                    break;
                }
            }
        }

        if empty {
            break;
        }
    }

    total_distance
}

fn main() {
    let input = get_input();
    println!("Part 1: {:?}", part1(&input));
    println!("Part 2: {:?}", part2(&input));
}
