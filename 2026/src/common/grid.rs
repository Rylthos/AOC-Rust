use std::collections::HashSet;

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
