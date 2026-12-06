use itertools::Itertools;
use std::io::{BufRead, stdin};

fn zero_the_year(x: usize) -> usize {
    if x == 2026 { 0 } else { x }
}

fn decode_line(s: String) -> (usize, Vec<usize>) {
    let (u_src, vs_src) = s.split('-').collect_tuple().unwrap();
    let u = zero_the_year(u_src.parse().unwrap());

    let vs: Vec<_> = vs_src
        .split(',')
        .map(|a| zero_the_year(a.parse().unwrap()))
        .collect();

    (u, vs)
}

fn main() {
    let lines: Vec<String> = stdin().lock().lines().map(|line| line.unwrap()).collect();
    let adjacencies: Vec<_> = lines.into_iter().map(decode_line).collect();

    let distinct_vs: Vec<_> = adjacencies
        .iter()
        .cloned()
        .flat_map(|(u, mut vs)| {
            vs.push(u);
            vs
        })
        .sorted()
        .dedup()
        .collect();

    eprintln!("{distinct_vs:?} of length {}", distinct_vs.len());
}
