use std::hash::Hash;

use std::collections::HashMap;
use std::collections::HashSet;

use super::pos::*;

#[derive(Debug, Clone)]
pub struct Grid<P, T> {
    pub grid: HashMap<P, T>,
    pub inverse_grid: HashMap<T, P>,
}

impl<P: Eq + Hash + Copy, T: Eq + Hash + Copy> Grid<P, T> {
    pub fn new() -> Grid<P, T> {
        Grid {
            grid: HashMap::new(),
            inverse_grid: HashMap::new(),
        }
    }

    pub fn insert(&mut self, value: T, position: P) {
        self.grid.insert(position, value);
        self.inverse_grid.insert(value, position);
    }
}

pub fn parse_sparse_grid(
    input: &Vec<String>,
    empty: char,
) -> (HashSet<(usize, usize)>, usize, usize) {
    let mut grid = HashSet::new();
    let mut width = 0;
    let mut height = 0;
    for (y, line) in (0..).zip(input.iter()) {
        height = usize::max(y + 1, height);
        for (x, c) in (0..).zip(line.chars()) {
            width = usize::max(x + 1, width);
            if c != empty {
                grid.insert((x, y));
            }
        }
    }
    (grid, width, height)
}
