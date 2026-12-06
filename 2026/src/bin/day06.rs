use aoc_2026::common::graph::*;
use aoc_2026::common::grid::*;
use aoc_2026::common::input::*;
use aoc_2026::common::pos::*;

use std::collections::HashMap;
use std::collections::HashSet;
use std::collections::VecDeque;

type Pos = Pos2<usize>;

fn parse_input(lines: &Vec<String>) -> Graph {
    let mut grid = Graph::new();
    for line in lines.iter() {
        let separator = line.find('-').unwrap();
        let v1: usize = line[0..separator].parse().unwrap();

        let mut current = separator + 1;
        while let Some(next) = line[current..].find(',') {
            let v = line[current..(current + next)].parse().unwrap();
            grid.add_edge(v1, v);
            current += next + 1;
        }
        grid.add_edge(v1, line[current..].parse().unwrap());
    }
    grid
}

fn find_corners(graph: &Graph) -> HashSet<usize> {
    graph
        .edges
        .iter()
        .filter(|(_, e)| e.len() == 2)
        .map(|(m, _)| *m)
        .collect::<HashSet<usize>>()
}

fn find_middle(graph: &Graph) -> usize {
    let mut current_set = find_corners(graph);
    let mut visited = HashSet::new();

    let mut next_set = HashSet::new();

    loop {
        for v in current_set.iter() {
            next_set = next_set
                .union(&graph.edges.get(&v).unwrap())
                .map(|d| *d)
                .collect();
        }

        visited = visited.union(&current_set).map(|d| *d).collect();
        current_set = next_set
            .iter()
            .filter(|v| !visited.contains(v))
            .map(|d| *d)
            .collect();

        if current_set.len() == 1 {
            return *current_set.iter().nth(0).unwrap();
        }
    }
}

fn solve_grid(graph: &Graph) -> (Grid<Pos, usize>, usize) {
    let corners = find_corners(graph);

    let first_corner = corners.iter().nth(0).unwrap();

    let mut grid = Grid::new();
    grid.insert(*first_corner, Pos2::new(0, 0));

    let mut queue = graph
        .edges
        .get(&first_corner)
        .unwrap()
        .iter()
        .map(|d| *d)
        .collect::<VecDeque<usize>>();

    let mut size = 0;

    // Outline
    loop {
        if queue.is_empty() {
            break;
        }

        let next = queue.pop_front().unwrap();
        let neighbours = graph.edges.get(&next).unwrap();
        if neighbours.len() == 4 {
            continue;
        }

        if neighbours.len() != 2 {
            for v in neighbours {
                if !grid.inverse_grid.contains_key(v) {
                    queue.push_back(*v);
                }
            }
        }

        if grid.inverse_grid.contains_key(&next) {
            continue;
        }

        for v in neighbours {
            if grid.inverse_grid.contains_key(v) {
                let position = grid.inverse_grid.get(&v).unwrap();
                if position.y == 0
                    && !grid
                        .grid
                        .contains_key(&Pos2::new(position.x + 1, position.y))
                {
                    size = usize::max(size, position.x + 1);
                    grid.insert(next, Pos2::new(position.x + 1, position.y));
                } else {
                    grid.insert(next, Pos2::new(position.x, position.y + 1));
                }
            }
        }
    }

    for y in 1..=size {
        for x in 1..=size {
            let up = grid.grid.get(&Pos2::new(x, y - 1)).unwrap();
            let left = grid.grid.get(&Pos2::new(x - 1, y)).unwrap();

            let options = graph
                .edges
                .get(&up)
                .unwrap()
                .intersection(&graph.edges.get(left).unwrap())
                .collect::<Vec<&usize>>();

            for o in options {
                if grid.inverse_grid.contains_key(&o) {
                    continue;
                } else {
                    grid.insert(*o, Pos2::new(x, y));
                }
            }
        }
    }

    assert_eq!(grid.grid.len(), grid.inverse_grid.len());

    (grid, size + 1)
}

fn transform_grid(grid: &Grid<Pos, usize>, transform: impl Fn(Pos) -> Pos) -> Grid<Pos, usize> {
    let mut new_grid = Grid::new();

    for (p, v) in grid.grid.iter() {
        new_grid.insert(*v, transform(*p));
    }

    new_grid
}

fn position(
    width: usize,
    grid: &Grid<Pos, usize>,
    constraints: HashMap<usize, Pos>,
) -> Option<Grid<Pos, usize>> {
    let no_transform = |p: Pos| Pos2::new(p.x, p.y);
    let reflect_x = |p: Pos| Pos2::new(width - p.x, p.y);
    let reflect_y = |p: Pos| Pos2::new(p.x, width - p.y);
    let reflect_xy = |p: Pos| Pos2::new(p.y, p.x);
    let rotate_90 = |p: Pos| Pos2::new(width - p.y, p.x);
    let rotate_180 = |p: Pos| Pos2::new(width - p.x, width - p.y);
    let rotate_270 = |p: Pos| Pos2::new(p.y, width - p.x);

    let transforms: Vec<&dyn Fn(Pos) -> Pos> = vec![
        &no_transform,
        &reflect_x,
        &reflect_y,
        &reflect_xy,
        &rotate_90,
        &rotate_180,
        &rotate_270,
    ];
    for transform in transforms {
        let current_grid = transform_grid(grid, transform);

        let pos1 = current_grid.inverse_grid.get(&1).unwrap();
        let pos2 = constraints.get(&1).unwrap();
        if pos1.x > pos2.x || pos1.y > pos2.y {
            continue;
        }
        let transform = (pos2.x - pos1.x, pos2.y - pos1.y);

        let transformed = transform_grid(&current_grid, |p| {
            Pos2::new(p.x + transform.0, p.y + transform.1)
        });
        assert_eq!(
            transformed.inverse_grid.get(&1).unwrap(),
            constraints.get(&1).unwrap()
        );
        if transformed.inverse_grid.get(&2).unwrap() == constraints.get(&2).unwrap()
            && transformed.inverse_grid.get(&3).unwrap() == constraints.get(&3).unwrap()
        {
            return Some(transformed);
        }
    }

    return None;
}

fn part2(graph: &Graph) -> Pos {
    let (grid, width) = solve_grid(&graph);
    let constraints = HashMap::from([
        (1, Pos2::new(47, 30)),
        (2, Pos2::new(29, 59)),
        (3, Pos2::new(56, 35)),
    ]);
    let positioned = position(width, &grid, constraints);

    return *positioned.unwrap().inverse_grid.get(&2026).unwrap();
}

fn main() {
    let graph = parse_input(&get_input());
    println!("Part 1: {}", find_middle(&graph));
    let pos = part2(&graph);
    println!("Part 2: {},{}", pos.x, pos.y);
}

#[cfg(test)]
mod tests_day06 {
    use super::*;

    #[test]
    fn test_example_part1() {
        assert_eq!(
            find_middle(&parse_input(&read_file("inputs/day06/example.txt"))),
            6
        );
    }

    #[test]
    fn test_example_part2() {
        let graph = parse_input(&read_file("inputs/day06/example.txt"));
        let constraints = HashMap::from([
            (1, Pos2::new(11, 20)),
            (2, Pos2::new(10, 22)),
            (3, Pos2::new(12, 20)),
        ]);
        let (grid, width) = solve_grid(&graph);
        let positioned = position(width, &grid, constraints);
        assert_eq!(
            *positioned.unwrap().inverse_grid.get(&7).unwrap(),
            Pos2::new(12, 22)
        );
    }
}
