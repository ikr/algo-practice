use itertools::Itertools;
use std::io::{BufRead, stdin};

fn main() {
    let lines: Vec<String> = stdin().lock().lines().map(|line| line.unwrap()).collect();
    let xs: Vec<u64> = lines.into_iter().map(|s| s.parse().unwrap()).collect();

    let tri: [u64; 3] = xs
        .into_iter()
        .counts()
        .into_iter()
        .k_smallest_by_key(3, |(_, f)| *f)
        .map(|(x, _)| x)
        .collect_array()
        .unwrap();

    let result: u64 = tri.into_iter().product();
    println!("{result}");
}
