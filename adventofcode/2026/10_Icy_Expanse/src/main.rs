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

fn min_steps(grid: &[Vec<char>], source: Crd, targets: &[Crd]) -> usize {
    let [height, width] = [grid.len(), grid[0].len()];
    let mut steps: Vec<Vec<usize>> = vec![vec![usize::MAX; width]; height];
    steps[source[0]][source[1]] = 0;
    let mut q: VecDeque<Crd> = VecDeque::from([source]);

    while let Some(u) = q.pop_front() {
        for v in adjacent(grid, u) {
            if steps[v[0]][v[1]] == usize::MAX {
                if targets.contains(&v) {
                    return steps[u[0]][u[1]] + 1;
                }

                steps[v[0]][v[1]] = steps[u[0]][u[1]] + 1;
                q.push_back(v);
            }
        }
    }

    unreachable!()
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

    let result: usize = grids
        .into_iter()
        .map(|grid| {
            let robots = crds_of(&grid, '@');
            let shelters = crds_of(&grid, 'S');

            robots
                .into_iter()
                .map(|robot| min_steps(&grid, robot, &shelters))
                .sum::<usize>()
        })
        .product();

    println!("{result}");
}
