use ac_library::Dsu;
use itertools::Itertools;
use std::{
    collections::VecDeque,
    io::{BufRead, stdin},
    iter::once,
};

type Grid = Vec<Vec<char>>;
type Crd = [usize; 2];

fn crds_of(grid: &[Vec<char>], kind: char) -> Vec<Crd> {
    grid.iter()
        .enumerate()
        .flat_map(|(i, row)| {
            row.iter()
                .enumerate()
                .filter_map(|(j, &cell)| (cell == kind).then_some([i, j]))
                .collect::<Vec<_>>()
        })
        .collect()
}

fn adjacent(grid: &[Vec<char>], [i, j]: Crd) -> Vec<Crd> {
    assert_ne!(grid[i][j], '#');
    let [height, width] = [grid.len(), grid[0].len()];

    [
        (i != 0, [i.saturating_sub(1), j]),
        (j < width - 1, [i, j + 1]),
        (i < height - 1, [i + 1, j]),
        (j != 0, [i, j.saturating_sub(1)]),
    ]
    .into_iter()
    .filter_map(|(pred, [p, q])| (pred && grid[p][q] != '#').then_some([p, q]))
    .collect()
}

fn shelter_for_robot(grid: &[Vec<char>], shelters: &[Crd], robot: Crd) -> Crd {
    let [height, width] = [grid.len(), grid[0].len()];
    let mut dsu = Dsu::new(height * width);

    for (i, row) in grid.iter().enumerate() {
        for (j, &cell) in row.iter().enumerate() {
            if cell != '#' {
                for (pred, [p, q]) in [(j < width - 1, [i, j + 1]), (i < height - 1, [i + 1, j])] {
                    if pred && grid[p][q] != '#' {
                        dsu.merge(i * width + j, p * width + q);
                    }
                }
            }
        }
    }

    let [i, j] = robot;
    let result: Vec<_> = shelters
        .iter()
        .copied()
        .filter(|&[p, q]| dsu.leader(p * width + q) == dsu.leader(i * width + j))
        .collect();

    assert_eq!(result.len(), 1);
    result[0]
}

fn main() {
    let lines: Vec<String> = once(String::new())
        .chain(stdin().lock().lines().map(|line| line.unwrap()))
        .chain(once(String::new()))
        .collect();

    let split_indices: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter_map(|(i, line)| line.is_empty().then_some(i))
        .collect();

    let grids: Vec<Grid> = split_indices
        .into_iter()
        .array_windows()
        .map(|[i, j]| {
            lines[i + 1..j]
                .iter()
                .map(|line| line.chars().collect::<Vec<_>>())
                .collect::<Vec<_>>()
        })
        .collect();

    for grid in grids {
        let robots = crds_of(&grid, '@');
        let shelters = crds_of(&grid, 'S');

        for robot in robots {
            eprintln!("{:?}", shelter_for_robot(&grid, &shelters, robot));
        }
    }
}
