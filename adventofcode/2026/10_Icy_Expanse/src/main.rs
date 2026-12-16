use std::{
    io::{BufRead, stdin},
    iter::once,
};

use itertools::Itertools;

type Grid = Vec<Vec<char>>;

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

    eprintln!("{grids:?}\n{} grids", grids.len());
}
