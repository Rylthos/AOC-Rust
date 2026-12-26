use aoc_2026::common::input::*;

use std::collections::HashMap;

fn parse_input(input: &Vec<String>) -> (Vec<char>, usize, usize) {
    let seed: Vec<char> = input[0][6..].chars().collect();
    let start = &input[1][16..].parse().unwrap();
    let length = &input[2][17..].parse().unwrap();

    (seed.clone(), *start, *length)
}

fn solve(seed: &Vec<char>, start: usize, length: usize, part2: bool) -> String {
    let start = if part2 {
        start + 100000000000000
    } else {
        start
    };

    let mut current_string = seed.clone();

    let mut index = 0;

    while current_string.len() < start + length {
        let mut next_part = current_string[index..(index + index + 1)]
            .to_vec()
            .iter()
            .rev()
            .cloned()
            .collect();
        current_string.append(&mut next_part);

        index += 1;
    }

    current_string[(start - 1)..(start - 1) + length]
        .to_vec()
        .iter()
        .fold(String::new(), |mut s, a| {
            s.push(*a);
            s
        })
}

fn main() {
    let (seed, start, length) = parse_input(&get_input());
    println!("Part 1: {:?}", solve(&seed, start, length, false));
    println!("Part 2: {:?}", solve(&seed, start, length, true));
}

#[cfg(test)]
mod tests_day08 {
    use super::*;

    #[test]
    fn test_example_part1() {
        let (seed, start, length) = parse_input(&read_file("inputs/day08/example.txt"));
        assert_eq!(seed, vec!['a', 'b', 'c', 'd', 'e']);
        assert_eq!(start, 60);
        assert_eq!(length, 8);
        assert_eq!(solve(&seed, start, length, false), "dceacbed");
    }

    #[test]
    fn test_example_part2() {
        let (seed, start, length) = parse_input(&read_file("inputs/day08/example.txt"));
        assert_eq!(seed, vec!['a', 'b', 'c', 'd', 'e']);
        assert_eq!(start, 60);
        assert_eq!(length, 8);
        assert_eq!(solve(&seed, start, length, true), "edebcaac");
    }
}
