use aoc_2026::common::input::*;

use std::collections::HashSet;

#[derive(Debug, PartialEq, Clone, Copy)]
enum Operation {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Map(usize, usize),
    Octal,
    Backspace,
}

fn convert_char_to_usize(c: char) -> usize {
    c.to_digit(10).unwrap() as usize
}

fn parse_operation(set: &str) -> Operation {
    match set.chars().nth(0).unwrap() {
        '*' => Operation::Multiply(convert_char_to_usize(set.chars().nth(1).unwrap())),
        '/' => Operation::Divide(convert_char_to_usize(set.chars().nth(1).unwrap())),
        'o' => Operation::Octal,
        'b' => Operation::Backspace,
        _ => {
            if set.len() > 1 {
                Operation::Map(
                    convert_char_to_usize(set.chars().nth(0).unwrap()),
                    convert_char_to_usize(set.chars().nth(3).unwrap()),
                )
            } else {
                Operation::Append(convert_char_to_usize(set.chars().nth(0).unwrap()))
            }
        }
    }
}

fn parse_input(input: &String) -> Vec<Operation> {
    let mut start_index = 0;

    let mut operations = Vec::new();

    loop {
        if start_index >= input.len() {
            break;
        }
        if input.chars().nth(start_index).unwrap() != '[' {
            start_index += 1;
            continue;
        }

        let mut end_index = start_index + 1;

        while input.chars().nth(end_index).unwrap() != ']' {
            end_index += 1;
        }

        operations.push(parse_operation(&input[(start_index + 1)..end_index]));

        start_index = end_index;
    }

    operations
}

fn apply_operation(value: usize, op: Operation) -> usize {
    match op {
        Operation::Append(a) => {
            if value == 0 {
                a
            } else {
                value * 10 + a
            }
        }
        Operation::Divide(a) => value / a,
        Operation::Multiply(a) => value * a,
        Operation::Map(a, b) => value
            .to_string()
            .chars()
            .map(|c| c.to_digit(10).unwrap() as usize)
            .map(|d| if d == a { b } else { d })
            .fold(0, |sum, a| sum * 10 + a),
        Operation::Backspace => value / 10,
        Operation::Octal => format!("{value:o}").parse().unwrap(),
    }
}

fn expand(current: HashSet<usize>, input: &Vec<Operation>, depth: i32) -> HashSet<usize> {
    if depth == 0 {
        return current;
    }

    let mut new = HashSet::new();

    for op in input.iter() {
        for a in current.iter() {
            let new_value = apply_operation(*a, *op);
            if new_value >= 10000 {
                new.insert(*a);
            } else {
                new.insert(new_value);
            }
        }
    }

    if new.len() == current.len() {
        return new;
    }

    return expand(new, input, depth - 1);
}

fn solve(input: &Vec<Operation>, limit: bool) -> usize {
    let output = expand(HashSet::from([0]), &input, if limit { 3 } else { -1 });

    output.iter().fold(0, |sum, a| sum + a)
}

fn main() {
    let input = parse_input(&get_input()[0]);
    println!("{:?}", input);
    println!("Part 1: {}", solve(&input, true));
    println!("Part 2: {}", solve(&input, false));
}

#[cfg(test)]
mod tests_day05 {
    use super::*;

    #[test]
    fn test_example_part1() {
        assert_eq!(
            solve(
                &parse_input(&read_file("inputs/day05/example.txt")[0]),
                true
            ),
            4268
        );
    }

    #[test]
    fn test_example_part2() {
        assert_eq!(
            solve(
                &parse_input(&read_file("inputs/day05/example.txt")[0]),
                false
            ),
            35332647
        );
    }
}
