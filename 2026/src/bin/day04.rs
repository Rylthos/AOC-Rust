use aoc_2026::common::grid::*;
use aoc_2026::common::input::*;
use aoc_2026::common::maths::*;

use std::collections::HashSet;

#[derive(Debug, PartialEq, Clone, Copy)]
enum Colour {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Unknown,
}

fn parse_string(line: &String) -> Vec<Colour> {
    line.chars()
        .map(|c| match c {
            'r' => Colour::Red,
            'o' => Colour::Orange,
            'y' => Colour::Yellow,
            'g' => Colour::Green,
            'b' => Colour::Blue,
            'v' => Colour::Violet,
            '?' => Colour::Unknown,
            _ => panic!("Unknown colour"),
        })
        .collect::<Vec<Colour>>()
}

fn parse_input(lines: &Vec<String>) -> Vec<Vec<Colour>> {
    lines
        .iter()
        .map(|line| parse_string(line))
        .collect::<Vec<Vec<Colour>>>()
}

fn calculate_barcode_length(barcode: &Vec<Colour>) -> usize {
    for i in 1..=barcode.len() {
        let mut found = true;
        for j in 0..i {
            let mut current_colour = Colour::Unknown;
            for k in (j..barcode.len()).step_by(i) {
                if current_colour == Colour::Unknown && barcode[k] != current_colour {
                    current_colour = barcode[k];
                }
                if barcode[k] != current_colour && barcode[k] != Colour::Unknown {
                    found = false;
                    break;
                }
            }
            if !found {
                break;
            }
        }

        if found {
            return i;
        }
    }

    0
}

fn solve(input: &Vec<Vec<Colour>>) -> usize {
    input
        .iter()
        .fold(0, |sum, line| sum + calculate_barcode_length(&line))
}

fn part2(input: &Vec<Vec<Colour>>) -> usize {
    let mut extend = Vec::new();

    for mut line in input.clone().iter_mut() {
        extend.append(&mut line);
    }

    solve(&vec![extend])
}

fn main() {
    let input = parse_input(&get_input());
    println!("Part 1: {}", solve(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests_day04 {
    use super::*;

    #[test]
    fn test_example_part1() {
        assert_eq!(
            calculate_barcode_length(&parse_string(&"rgbrgbrgbr".to_string())),
            3
        );
        assert_eq!(
            calculate_barcode_length(&parse_string(&"?rv".to_string())),
            2
        );
        assert_eq!(
            calculate_barcode_length(&parse_string(&"o??v???y".to_string())),
            5
        );
        assert_eq!(
            calculate_barcode_length(&parse_string(&"??bg?v??".to_string())),
            4
        );
        assert_eq!(
            calculate_barcode_length(&parse_string(&"??b?????".to_string())),
            1
        );
        assert_eq!(
            calculate_barcode_length(&parse_string(&"b?rr".to_string())),
            4
        );

        assert_eq!(
            solve(&parse_input(&read_file("inputs/day04/example.txt"))),
            16
        );
    }

    #[test]
    fn test_example_part2() {
        assert_eq!(
            calculate_barcode_length(&parse_string(
                &"rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"
                    .to_string()
            )),
            16
        )
    }
}
