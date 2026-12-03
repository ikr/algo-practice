use std::io::{BufRead, stdin};

fn main() {
    let grid: Vec<Vec<char>> = stdin()
        .lock()
        .lines()
        .map(|line| line.unwrap().chars().collect())
        .collect();

    let height = grid.len() as i32;
    let width = grid[0].len() as i32;
    let in_bounds = |i: i32, j: i32| -> bool { 0 <= i && i < height && 0 <= j && j < width };

    let mut result = 0;

    for d in 1..height.min(width) {
        for di in -d + 1..=0 {
            let dj = d + di;

            for i in 0..height {
                for j in 0..width {
                    if [
                        (i, j),
                        (i + di, j + dj),
                        (i + di + dj, j + dj - di),
                        (i + dj, j - di),
                    ]
                    .into_iter()
                    .all(|(ro, co)| in_bounds(ro, co) && grid[ro as usize][co as usize] == '#')
                    {
                        result += 1;
                    }
                }
            }
        }
    }

    println!("{result}");
}
