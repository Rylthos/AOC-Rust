use std::env;
use std::fs::File;
use std::io::prelude::*;
use std::path::Path;

use std::collections::HashMap;

fn get_input() -> Vec<u64> {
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
        .map(|s| s.parse::<u64>().unwrap())
        .collect()
}

fn solve(input: Vec<u64>, most_items: bool) -> u64 {
    let mut map = HashMap::new();

    for i in input.iter() {
        if map.contains_key(i) {
            map.insert(i, map.get(i).unwrap() + 1);
        } else {
            map.insert(i, 0);
        }
    }

    let mut list = map.into_iter().collect::<Vec<_>>();

    list.sort_by(|(_, a), (_, b)| if most_items { b.cmp(a) } else { a.cmp(b) });

    return list[0].0 * list[1].0 * list[2].0;
}

fn main() {
    let input = get_input();
    println!("Part 1: {:?}", solve(input.clone(), true));
    println!("Part 2: {:?}", solve(input.clone(), false));
}
