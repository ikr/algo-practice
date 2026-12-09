use std::io::{BufRead, stdin};

fn deduce_trace(grid: &[Vec<char>], [i, j]: [usize; 2]) -> Option<char> {
    assert_eq!(grid[i][j], '.');
    let [height, width] = [grid.len(), grid[0].len()];

    let nei_n = if i == 0 { '#' } else { grid[i - 1][j] };
    let nei_e = if j >= width { '#' } else { grid[i][j + 1] };
    let nei_s = if i >= height { '#' } else { grid[i + 1][j] };
    let nei_w = if j == 0 { '#' } else { grid[i][j - 1] };

    match [nei_n, nei_e, nei_s, nei_w] {
        ['#', _, _, '#'] => Some('F'),
        ['#', '#', _, _] => Some('7'),
        [_, '#', '#', _] => Some('J'),
        [_, _, '#', '#'] => Some('L'),
        _ => None,
    }
}

fn trace_own_cost(t: char) -> i32 {
    match t {
        '|' => 2,
        '-' => 3,
        'F' => 5,
        '7' => 7,
        'L' => 11,
        'J' => 13,
        _ => unreachable!(),
    }
}

fn main() {
    let grid: Vec<Vec<char>> = stdin()
        .lock()
        .lines()
        .map(|line| line.unwrap().chars().collect())
        .collect();

    eprintln!("{grid:?}");
}
