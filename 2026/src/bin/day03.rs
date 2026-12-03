use aoc_2026::common::grid::*;
use aoc_2026::common::input::*;
use aoc_2026::common::maths::*;

use std::collections::HashSet;

fn solve(grid: &HashSet<(usize, usize)>, width: usize, height: usize, rotate: bool) -> i64 {
    assert_eq!(width, height);
    let mut count = 0;
    for y in 0..width {
        for x in 0..width {
            if !grid.contains(&(x, y)) {
                continue;
            }

            let y_extent = if rotate { width - y } else { 1 };

            for x1 in 1..(width - x) {
                for y1 in 0..y_extent {
                    if y1 > x || x + x1 < y1 {
                        continue;
                    }

                    if !grid.contains(&(x + x1, y + y1))
                        || !grid.contains(&(x + x1 - y1, y + x1 + y1))
                        || !grid.contains(&(x - y1, y + x1))
                    {
                        continue;
                    } else {
                        count += 1;
                    }
                }
            }
        }
    }
    count
}

fn main() {
    let (grid, width, height) = parse_sparse_grid(&get_input(), '.');
    println!("Part 1: {:?}", solve(&grid, width, height, false));
    println!("Part 2: {:?}", solve(&grid, width, height, true));
}

#[cfg(test)]
mod tests_day03 {
    use super::*;

    #[test]
    fn test_example_part1() {
        let run_example = |path, expected| {
            let (grid, width, height) = parse_sparse_grid(&read_file(path), '.');
            assert_eq!(solve(&grid, width, height, false), expected);
        };
        run_example("inputs/day03/example_1_01.txt", 1);
        run_example("inputs/day03/example_1_02.txt", 1);
        run_example("inputs/day03/example_1_03.txt", 1);
        run_example("inputs/day03/example_1_04.txt", 1);
        run_example("inputs/day03/example_1_05.txt", 2);
        run_example("inputs/day03/example_1_06.txt", 2);
        run_example("inputs/day03/example_1_07.txt", 2);
        run_example("inputs/day03/example_1_08.txt", 2);
        run_example("inputs/day03/example_1_09.txt", 5);
        run_example("inputs/day03/example_1_10.txt", 30);
    }

    #[test]
    fn test_example_part2() {
        let run_example = |path, expected| {
            let (grid, width, height) = parse_sparse_grid(&read_file(path), '.');
            assert_eq!(solve(&grid, width, height, true), expected);
        };
        run_example("inputs/day03/example_2_01.txt", 1);
        run_example("inputs/day03/example_2_02.txt", 1);
        run_example("inputs/day03/example_2_03.txt", 1);
        run_example("inputs/day03/example_2_04.txt", 1);
        run_example("inputs/day03/example_2_05.txt", 6);
        run_example("inputs/day03/example_2_06.txt", 6);
        run_example("inputs/day03/example_2_07.txt", 5);
        run_example("inputs/day03/example_2_08.txt", 196);
    }
}
