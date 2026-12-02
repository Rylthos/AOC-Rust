use aoc_2026::common::input::*;

use std::collections::HashMap;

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

fn parse_input(input: &Vec<String>) -> Vec<u64> {
    input.iter().map(|s| s.parse::<u64>().unwrap()).collect()
}

fn main() {
    let input = parse_input(&get_input());
    println!("Part 1: {:?}", solve(input.clone(), true));
    println!("Part 2: {:?}", solve(input.clone(), false));
}

#[cfg(test)]
mod tests_day01 {
    use super::*;

    #[test]
    fn test_example_part1() {
        let input = parse_input(&read_file("inputs/day01/example.txt"));
        assert_eq!(solve(input, true), 186276);
    }

    #[test]
    fn test_example_part2() {
        let input = parse_input(&read_file("inputs/day01/example.txt"));
        assert_eq!(solve(input, false), 193050);
    }
}
