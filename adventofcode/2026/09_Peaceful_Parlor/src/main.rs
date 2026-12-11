use ac_library::Dsu;
use std::io::{BufRead, stdin};

type Grid = Vec<Vec<u8>>;

fn deduce_trace(grid: &[Vec<u8>], [i, j]: [usize; 2]) -> Option<u8> {
    assert_eq!(grid[i][j], b'.');
    let [height, width] = [grid.len(), grid[0].len()];

    let nei_n = if i == 0 { b'#' } else { grid[i - 1][j] };
    let nei_e = if j >= width - 1 { b'#' } else { grid[i][j + 1] };
    let nei_s = if i >= height - 1 {
        b'#'
    } else {
        grid[i + 1][j]
    };
    let nei_w = if j == 0 { b'#' } else { grid[i][j - 1] };

    match [nei_n, nei_e, nei_s, nei_w] {
        [b'#' | b'-' | b'J' | b'L', _, _, b'#' | b'|' | b'J' | b'7']
        | [_, b'-' | b'J' | b'7', b'|' | b'J' | b'L', _] => Some(b'F'),

        [b'#' | b'-' | b'J' | b'L', b'#' | b'|' | b'L' | b'F', _, _]
        | [_, _, b'|' | b'J' | b'L', b'-' | b'F' | b'L'] => Some(b'7'),

        [_, b'#' | b'|' | b'L' | b'F', b'#' | b'-' | b'7' | b'F', _]
        | [b'|' | b'7' | b'F', _, _, b'-' | b'F' | b'L'] => Some(b'J'),

        [_, _, b'#' | b'-' | b'7' | b'F', b'#' | b'|' | b'J' | b'7']
        | [b'|' | b'7' | b'F', b'-' | b'J' | b'7', _, _] => Some(b'L'),

        [b'#' | b'-' | b'J' | b'L', _, b'#' | b'-' | b'7' | b'F', _]
        | [_, b'-' | b'J' | b'7', _, b'-' | b'F' | b'L'] => Some(b'-'),

        [_, b'#' | b'|' | b'L' | b'F', _, b'#' | b'|' | b'J' | b'7']
        | [b'|' | b'7' | b'F', _, b'|' | b'J' | b'L', _] => Some(b'|'),
        _ => None,
    }
}

fn deduce_unknown_traces(mut grid: Grid) -> Grid {
    let [height, width] = [grid.len(), grid[0].len()];

    loop {
        let mut made_progress = false;

        for i in 0..height {
            for j in 0..width {
                if grid[i][j] == b'.'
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

fn trace_own_cost(t: u8) -> usize {
    match t {
        b'.' | b'#' => 0,
        b'|' => 2,
        b'-' => 3,
        b'F' => 5,
        b'7' => 7,
        b'L' => 11,
        b'J' => 13,
        _ => unreachable!(),
    }
}

fn grid_cost(grid: &[Vec<u8>]) -> usize {
    let mut result = 0;

    for (i, row) in grid.iter().enumerate() {
        for (j, &cell) in row.iter().enumerate() {
            result += trace_own_cost(cell) * (1 + i + 1000 * j);
        }
    }

    result
}

fn possible_traces_at(grid: &[Vec<u8>], [i, j]: [usize; 2]) -> Vec<u8> {
    let [height, width] = [grid.len(), grid[0].len()];

    let conn = [
        i != 0 && matches!(grid[i - 1][j], b'|' | b'7' | b'F'),
        j < width - 1 && matches!(grid[i][j + 1], b'-' | b'J' | b'7'),
        i < height - 1 && matches!(grid[i + 1][j], b'|' | b'J' | b'L'),
        j != 0 && matches!(grid[i][j - 1], b'-' | b'F' | b'L'),
    ];

    let wall = [
        i == 0 || matches!(grid[i - 1][j], b'#' | b'-' | b'J' | b'L'),
        j >= width - 1 || matches!(grid[i][j + 1], b'#' | b'|' | b'L' | b'F'),
        i >= height - 1 || matches!(grid[i + 1][j], b'#' | b'-' | b'7' | b'F'),
        j == 0 || matches!(grid[i][j - 1], b'#' | b'|' | b'J' | b'7'),
    ];

    let rules = [
        (b'|', [1, 3], [0, 2]),
        (b'-', [0, 2], [1, 3]),
        (b'F', [0, 3], [1, 2]),
        (b'7', [0, 1], [2, 3]),
        (b'L', [2, 3], [0, 1]),
        (b'J', [1, 2], [0, 3]),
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

fn adjacent_traces(trace: u8, [i, j]: [usize; 2]) -> Vec<[usize; 2]> {
    match trace {
        b'#' => vec![],
        b'|' => vec![[i - 1, j], [i + 1, j]],
        b'-' => vec![[i, j + 1], [i, j - 1]],
        b'F' => vec![[i, j + 1], [i + 1, j]],
        b'7' => vec![[i + 1, j], [i, j - 1]],
        b'L' => vec![[i - 1, j], [i, j + 1]],
        b'J' => vec![[i - 1, j], [i, j - 1]],
        _ => unreachable!(),
    }
}

fn num_cycles(grid: &[Vec<u8>]) -> usize {
    let [height, width] = [grid.len(), grid[0].len()];
    let mut dsu = Dsu::new(height * width);

    for (i, row) in grid.iter().enumerate() {
        for (j, &cell) in row.iter().enumerate() {
            for [p, q] in adjacent_traces(cell, [i, j]) {
                dsu.merge(i * width + j, p * width + q);
            }
        }
    }

    dsu.groups().into_iter().filter(|g| g.len() > 1).count()
}

fn find_unknow_crd(grid: &[Vec<u8>]) -> Option<[usize; 2]> {
    for (i, row) in grid.iter().enumerate() {
        for (j, &cell) in row.iter().enumerate() {
            if cell == b'.' {
                return Some([i, j]);
            }
        }
    }
    None
}

fn is_grid_possible(grid: &[Vec<u8>]) -> bool {
    for (p, row) in grid.iter().enumerate() {
        for (q, &cell) in row.iter().enumerate() {
            if cell != b'.' && cell != b'#' && !possible_traces_at(grid, [p, q]).contains(&cell) {
                return false;
            }
        }
    }
    true
}

fn discovery_branches_at(grid: Grid, [i, j]: [usize; 2]) -> Vec<Grid> {
    assert_eq!(grid[i][j], b'.');
    let mut result = vec![];

    for candidate in possible_traces_at(&grid, [i, j]) {
        let mut sub = grid.clone();
        sub[i][j] = candidate;
        sub = deduce_unknown_traces(sub);

        if is_grid_possible(&sub) {
            result.push(sub);
        }
    }

    result
}

fn discover(grid: Grid) -> Option<Grid> {
    if let Some(pq) = find_unknow_crd(&grid) {
        for sub in discovery_branches_at(grid, pq) {
            if let Some(sub_sub) = discover(sub) {
                return Some(sub_sub);
            }
        }

        None
    } else if num_cycles(&grid) == 1 {
        Some(grid)
    } else {
        None
    }
}

fn print_grid(grid: &[Vec<u8>]) {
    eprintln!();

    for row in grid {
        let s: String = row.iter().map(|&x| x as char).collect();
        eprintln!("{s}");
    }
}

fn main() {
    let mut grid: Grid = stdin()
        .lock()
        .lines()
        .map(|line| line.unwrap().bytes().collect())
        .collect();

    grid = deduce_unknown_traces(grid);
    print_grid(&grid);
    println!("{}", grid_cost(&grid));

    grid = discover(grid).unwrap();
    print_grid(&grid);
    println!("{}", grid_cost(&grid));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_possible_traces_at_1() {
        let grid = vec![vec![b'F', b'-', b'7'], vec![b'L', b'-', b'J']];
        assert_eq!(possible_traces_at(&grid, [1, 1]), vec![b'-']);
    }

    #[test]
    fn test_num_cycles_1() {
        let grid = vec![
            vec![b'F', b'-', b'-', b'-', b'-', b'7'],
            vec![b'L', b'-', b'-', b'-', b'7', b'|'],
            vec![b'F', b'-', b'7', b'#', b'|', b'|'],
            vec![b'L', b'-', b'J', b'#', b'L', b'J'],
        ];

        assert_eq!(num_cycles(&grid), 2);
    }
}
