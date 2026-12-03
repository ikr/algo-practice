use std::io::{BufRead, stdin};

fn main() {
    let grid: Vec<Vec<char>> = stdin()
        .lock()
        .lines()
        .map(|line| line.unwrap().chars().collect())
        .collect();

    let height = grid.len();
    let width = grid[0].len();
    let mut result = 0;

    for d in 1..height.min(width) {
        for i in 0..height - d {
            for j in 0..width - d {
                if [(i, j), (i + d, j), (i, j + d), (i + d, j + d)]
                    .into_iter()
                    .all(|(ro, co)| grid[ro][co] == '#')
                {
                    result += 1;
                }
            }
        }
    }

    println!("{result}");
}
