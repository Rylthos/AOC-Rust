use aoc_2026::common::input::*;
use aoc_2026::common::maths::*;

use std::collections::HashMap;

fn parse_input(input: &Vec<String>) -> Vec<char> {
    input
        .iter()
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

fn part1(input: &Vec<char>) -> i64 {
    let mapping = HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);

    input
        .iter()
        .fold((0, 0), |(current, distance), c| {
            let value = mapping.get(c).unwrap();
            (*value, distance + calc_distance(current, *value))
        })
        .1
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
    let input = parse_input(&get_input());
    println!("Part 1: {:?}", part1(&input));
    println!("Part 2: {:?}", part2(&input));
}

#[cfg(test)]
mod tests_day02 {
    use super::*;

    #[test]
    fn test_example_part1() {
        assert_eq!(part1(&"obbvb".chars().collect::<Vec<char>>()), 16);
        assert_eq!(part1(&"roygbv".chars().collect::<Vec<char>>()), 11);
        assert_eq!(part1(&"vbgyor".chars().collect::<Vec<char>>()), 30);
        assert_eq!(part1(&"vvvvvv".chars().collect::<Vec<char>>()), 35);
    }

    #[test]
    fn test_example_part2() {
        assert_eq!(part2(&"rybryb".chars().collect::<Vec<char>>()), 32);
        assert_eq!(part2(&"vrvbvg".chars().collect::<Vec<char>>()), 33);
        assert_eq!(part2(&"groovyyoyo".chars().collect::<Vec<char>>()), 55);
        assert_eq!(
            part2(&"roygbvroygbvroygbv".chars().collect::<Vec<char>>()),
            103
        );
    }
}
