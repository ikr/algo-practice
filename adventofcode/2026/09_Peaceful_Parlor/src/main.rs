use std::io::{BufRead, stdin};

const Y: bool = true;
const N: bool = false;

fn deduce_trace(grid: &[Vec<char>], [i, j]: [usize; 2]) -> Option<char> {
    assert_eq!(grid[i][j], '.');
    let [height, width] = [grid.len(), grid[0].len()];

    let nei_n = if i == 0 { '#' } else { grid[i - 1][j] };
    let nei_e = if j >= width - 1 { '#' } else { grid[i][j + 1] };
    let nei_s = if i >= height - 1 { '#' } else { grid[i + 1][j] };
    let nei_w = if j == 0 { '#' } else { grid[i][j - 1] };

    match [nei_n, nei_e, nei_s, nei_w] {
        ['#' | '-' | 'J' | 'L', _, _, '#' | '|' | 'J' | '7']
        | [_, '-' | 'J' | '7', '|' | 'J' | 'L', _] => Some('F'),

        ['#' | '-' | 'J' | 'L', '#' | '|' | 'L' | 'F', _, _]
        | [_, _, '|' | 'J' | 'L', '-' | 'F' | 'L'] => Some('7'),

        [_, '#' | '|' | 'L' | 'F', '#' | '-' | '7' | 'F', _]
        | ['|' | '7' | 'F', _, _, '-' | 'F' | 'L'] => Some('J'),

        [_, _, '#' | '-' | '7' | 'F', '#' | '|' | 'J' | '7']
        | ['|' | '7' | 'F', '-' | 'J' | '7', _, _] => Some('L'),

        ['#' | '-' | 'J' | 'L', _, '#' | '-' | '7' | 'F', _]
        | [_, '-' | 'J' | '7', _, '-' | 'F' | 'L'] => Some('-'),

        [_, '#' | '|' | 'L' | 'F', _, '#' | '|' | 'J' | '7']
        | ['|' | '7' | 'F', _, '|' | 'J' | 'L', _] => Some('|'),
        _ => None,
    }
}

fn deduce_unknown_traces(mut grid: Vec<Vec<char>>) -> Vec<Vec<char>> {
    let [height, width] = [grid[0].len(), grid[0].len()];

    loop {
        let mut made_progress = false;

        for i in 0..height {
            for j in 0..width {
                if grid[i][j] == '.'
                    && let Some(a) = deduce_trace(&grid, [i, j])
                {
                    grid[i][j] = a;
                    made_progress = true;
                }
            }
        }

        if !made_progress {
            break;
        }
    }

    grid
}

fn trace_own_cost(t: char) -> usize {
    match t {
        '.' | '#' => 0,
        '|' => 2,
        '-' => 3,
        'F' => 5,
        '7' => 7,
        'L' => 11,
        'J' => 13,
        _ => unreachable!(),
    }
}

fn grid_cost(grid: &[Vec<char>]) -> usize {
    let mut result = 0;

    for (i, row) in grid.iter().enumerate() {
        for (j, &cell) in row.iter().enumerate() {
            result += trace_own_cost(cell) * (1 + i + 1000 * j);
        }
    }

    result
}

fn possible_traces_at(grid: &[Vec<char>], [i, j]: [usize; 2]) -> Vec<char> {
    let [height, width] = [grid.len(), grid[0].len()];

    let conn = [
        i != 0 && matches!(grid[i - 1][j], '|' | '7' | 'F'),
        j < width - 1 && matches!(grid[i][j + 1], '-' | 'J' | '7'),
        i < height - 1 && matches!(grid[i + 1][j], '|' | 'J' | 'L'),
        j != 0 && matches!(grid[i][j - 1], '-' | 'F' | 'L'),
    ];

    let wall = [
        i == 0 || matches!(grid[i - 1][j], '#' | '-' | 'J' | 'L'),
        j >= width - 1 || matches!(grid[i][j + 1], '#' | '|' | 'L' | 'F'),
        i >= height - 1 || matches!(grid[i + 1][j], '#' | '-' | '7' | 'F'),
        j == 0 || matches!(grid[i][j - 1], '#' | '|' | 'J' | '7'),
    ];

    let rules = [
        ('|', [1, 3], [0, 2]),
        ('-', [0, 2], [1, 3]),
        ('F', [0, 3], [1, 2]),
        ('7', [0, 1], [2, 3]),
        ('L', [2, 3], [0, 1]),
        ('J', [1, 2], [0, 3]),
    ];

    rules
        .into_iter()
        .filter_map(|(t, conn_indices, wall_indices)| {
            let [i, j] = conn_indices;
            let [p, q] = wall_indices;
            (!conn[i] && !conn[j] && !wall[p] && !wall[q]).then_some(t)
        })
        .collect()
}

fn discover(mut grid: Vec<Vec<char>>, [i, j]: [usize; 2]) -> Option<Vec<Vec<char>>> {
    todo!()
}

fn main() {
    let mut grid: Vec<Vec<char>> = stdin()
        .lock()
        .lines()
        .map(|line| line.unwrap().chars().collect())
        .collect();

    grid = deduce_unknown_traces(grid);
    let result = grid_cost(&grid);
    for row in grid {
        let s: String = row.into_iter().collect();
        eprintln!("{s}");
    }
    println!("{result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_true() {
        assert_eq!(1, 1);
    }
}
