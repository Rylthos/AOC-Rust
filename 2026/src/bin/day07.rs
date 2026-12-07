use aoc_2026::common::input::*;
use aoc_2026::common::pos::*;

use regex::Regex;
use z3::Optimize;
use z3::SatResult;
use z3::Solver;
use z3::ast::{Bool, Int, Real};

use std::collections::HashMap;
use std::collections::HashSet;
use std::collections::VecDeque;

#[derive(Debug)]
enum Options {
    At(Pos2_isize),
    Offset(String, Pos2_isize),
    Between(String, String),
}

fn parse_input(lines: &Vec<String>) -> HashMap<String, Vec<Options>> {
    let mut rules: HashMap<String, Vec<Options>> = HashMap::new();

    for line in lines.iter() {
        if let Some(_) = line.find("at") {
            let re = Regex::new(r"(?<id>[A-Z]+) is at (?<x>[0-9]+),(?<y>[0-9]+)").unwrap();
            let Some(matches) = re.captures(line) else {
                panic!();
            };

            let id = matches["id"].to_string();
            let x: isize = matches["x"].parse().unwrap();
            let y: isize = matches["y"].parse().unwrap();

            if rules.contains_key(&id.clone()) {
                rules
                    .get_mut(&id.clone())
                    .unwrap()
                    .push(Options::At(Pos2_isize::new(x, y)));
            } else {
                rules.insert(id.clone(), vec![Options::At(Pos2_isize::new(x, y))]);
            }
        } else if let Some(_) = line.find("from") {
            let re = Regex::new(
                r"(?<id>[A-Z]+) is (?<x>\+?-?[0-9]+),(?<y>\+?-?[0-9]+) from (?<from>[A-Z]+)",
            )
            .unwrap();
            let Some(matches) = re.captures(line) else {
                panic!();
            };

            let id = matches["id"].to_string();
            let from = matches["from"].to_string();
            let x: isize = matches["x"].parse().unwrap();
            let y: isize = matches["y"].parse().unwrap();

            if rules.contains_key(&id.clone()) {
                rules
                    .get_mut(&id.clone())
                    .unwrap()
                    .push(Options::Offset(from.clone(), Pos2_isize::new(x, y)));
            } else {
                rules.insert(
                    id.clone(),
                    vec![Options::Offset(from.clone(), Pos2_isize::new(x, y))],
                );
            }
        } else if let Some(_) = line.find("between") {
            let re = Regex::new(r"(?<id>[A-Z]+) is between (?<a>[A-Z]+) and (?<b>[A-Z]+)").unwrap();
            let Some(matches) = re.captures(line) else {
                panic!();
            };

            let id = matches["id"].to_string();
            let a = matches["a"].to_string();
            let b = matches["b"].to_string();

            if rules.contains_key(&id.clone()) {
                rules
                    .get_mut(&id.clone())
                    .unwrap()
                    .push(Options::Between(a.clone(), b.clone()));
            } else {
                rules.insert(id.clone(), vec![Options::Between(a.clone(), b.clone())]);
            }
        } else {
            panic!("Unknown");
        }
    }

    rules
}

fn generate_z3(rules: &HashMap<String, Vec<Options>>) -> (Solver, HashMap<String, (Real, Real)>) {
    let solver = Solver::new();

    let mut point_vars: HashMap<String, (Real, Real)> = HashMap::new();

    let mut get_value = |name: &str| {
        point_vars
            .entry(name.to_string())
            .or_insert_with(|| {
                (
                    Real::new_const(format!("{}_x", name)),
                    Real::new_const(format!("{}_y", name)),
                )
            })
            .clone()
    };

    for (node, options) in rules.iter() {
        let (nx, ny) = get_value(node);

        for o in options {
            match o {
                Options::At(p) => {
                    solver.assert(&nx.eq(Real::from_rational(p.x as i64, 1)));
                    solver.assert(&ny.eq(Real::from_rational(p.y as i64, 1)));
                }
                Options::Offset(f, o) => {
                    let (fx, fy) = get_value(f);

                    solver.assert(&nx.eq(&(&fx + Real::from_rational(o.x as i64, 1))));
                    solver.assert(&ny.eq(&(&fy + Real::from_rational(o.y as i64, 1))));
                }
                Options::Between(a, b) => {
                    let (ax, ay) = get_value(a);
                    let (bx, by) = get_value(b);

                    solver.assert(&nx.eq(&(&ax + &bx) * Real::from_rational(1, 2)));
                    solver.assert(&ny.eq(&(&ay + &by) * Real::from_rational(1, 2)));
                }
            }
        }
    }

    (solver, point_vars)
}

fn get_solution(target: &str, solver: &Solver, vars: &HashMap<String, (Real, Real)>) -> Pos2_isize {
    let (tx, ty) = vars.get(target).unwrap();

    match solver.check() {
        SatResult::Sat => {
            let model = solver.get_model().unwrap();
            let x = model.eval(tx, true).unwrap();
            let y = model.eval(ty, true).unwrap();

            return Pos2_isize::new(x.approx_f64() as isize, y.approx_f64() as isize);
        }
        SatResult::Unsat => println!("No solution"),
        SatResult::Unknown => println!("Solver returned unknown"),
    }

    Pos2_isize::new(-1, -1)
}

fn main() {
    let rules = parse_input(&get_input());
    let (solver, vars) = generate_z3(&rules);
    let part1 = get_solution("SHOVEL", &solver, &vars);
    println!("Part 1: {},{}", part1.x, part1.y);

    let part2 = get_solution("X", &solver, &vars);
    println!("Part 2: {},{}", part2.x, part2.y);
}

#[cfg(test)]
mod tests_day07 {
    use super::*;

    #[test]
    fn test_example_part1() {
        let rules = parse_input(&read_file("inputs/day07/example.txt"));
        let (solver, rules) = generate_z3(&rules);
        let pos = get_solution("SHOVEL", &solver, &rules);

        assert_eq!(pos, Pos2::new(10185, 13797));
    }
}
