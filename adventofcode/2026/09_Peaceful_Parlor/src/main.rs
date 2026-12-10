use ac_library::Dsu;
use std::io::{BufRead, stdin};

type Grid = Vec<Vec<char>>;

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

fn deduce_unknown_traces(mut grid: Grid) -> Grid {
    let [height, width] = [grid.len(), grid[0].len()];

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

fn adjacent_traces(trace: char, [i, j]: [usize; 2]) -> Vec<[usize; 2]> {
    match trace {
        '#' => vec![],
        '|' => vec![[i - 1, j], [i + 1, j]],
        '-' => vec![[i, j + 1], [i, j - 1]],
        'F' => vec![[i, j + 1], [i + 1, j]],
        '7' => vec![[i + 1, j], [i, j - 1]],
        'L' => vec![[i - 1, j], [i, j + 1]],
        'J' => vec![[i - 1, j], [i, j - 1]],
        _ => unreachable!(),
    }
}

fn num_cycles(grid: &[Vec<char>]) -> usize {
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

fn find_unknow_crd(grid: &[Vec<char>]) -> Option<[usize; 2]> {
    for (i, row) in grid.iter().enumerate() {
        for (j, &cell) in row.iter().enumerate() {
            if cell == '.' {
                return Some([i, j]);
            }
        }
    }
    None
}

fn is_grid_possible(grid: &[Vec<char>]) -> bool {
    for (p, row) in grid.iter().enumerate() {
        for (q, &cell) in row.iter().enumerate() {
            if cell != '.' && cell != '#' && !possible_traces_at(grid, [p, q]).contains(&cell) {
                return false;
            }
        }
    }
    true
}

fn discovery_branches_at(grid: Grid, [i, j]: [usize; 2]) -> Vec<Grid> {
    assert_eq!(grid[i][j], '.');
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

fn print_grid(grid: &[Vec<char>]) {
    eprintln!();

    for row in grid {
        let s: String = row.iter().copied().collect();
        eprintln!("{s}");
    }
}

fn main() {
    let mut grid: Grid = stdin()
        .lock()
        .lines()
        .map(|line| line.unwrap().chars().collect())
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
        let grid = vec![vec!['F', '-', '7'], vec!['L', '-', 'J']];
        assert_eq!(possible_traces_at(&grid, [1, 1]), vec!['-']);
    }

    #[test]
    fn test_num_cycles_1() {
        let grid = vec![
            vec!['F', '-', '-', '-', '-', '7'],
            vec!['L', '-', '-', '-', '7', '|'],
            vec!['F', '-', '7', '#', '|', '|'],
            vec!['L', '-', 'J', '#', 'L', 'J'],
        ];

        assert_eq!(num_cycles(&grid), 2);
    }
}
