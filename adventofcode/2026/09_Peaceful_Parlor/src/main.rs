use ac_library::Dsu;
use itertools::Itertools;
use std::{
    collections::VecDeque,
    io::{BufRead, stdin},
};

const W: u8 = b'#';
const O: u8 = b'.';
const I: u8 = b'|';
const H: u8 = b'-';
const F: u8 = b'F';
const T: u8 = b'7';
const L: u8 = b'L';
const J: u8 = b'J';

type Grid = Vec<Vec<u8>>;
type Varcell = [u8; 3];

fn deduce_trace_at(grid: &[Vec<u8>], varcells: &[Varcell], [i, j]: [usize; 2]) -> Option<u8> {
    assert_eq!(get_trace_at(grid, varcells, [i, j]), O);
    let [height, width] = [grid.len(), grid[0].len()];

    let nei_n = if i == 0 {
        W
    } else {
        get_trace_at(grid, varcells, [i - 1, j])
    };

    let nei_e = if j >= width - 1 {
        W
    } else {
        get_trace_at(grid, varcells, [i, j + 1])
    };

    let nei_s = if i >= height - 1 {
        W
    } else {
        get_trace_at(grid, varcells, [i + 1, j])
    };

    let nei_w = if j == 0 {
        W
    } else {
        get_trace_at(grid, varcells, [i, j - 1])
    };

    match [nei_n, nei_e, nei_s, nei_w] {
        [W | H | J | L, _, _, W | I | J | T] | [_, H | J | T, I | J | L, _] => Some(F),
        [W | H | J | L, W | I | L | F, _, _] | [_, _, I | J | L, H | F | L] => Some(T),
        [_, W | I | L | F, W | H | T | F, _] | [I | T | F, _, _, H | F | L] => Some(J),
        [_, _, W | H | T | F, W | I | J | T] | [I | T | F, H | J | T, _, _] => Some(L),
        [W | H | J | L, _, W | H | T | F, _] | [_, H | J | T, _, H | F | L] => Some(H),
        [_, W | I | L | F, _, W | I | J | T] | [I | T | F, _, I | J | L, _] => Some(I),
        _ => None,
    }
}

fn deduce_unknown_traces(mut grid: Grid) -> Grid {
    let [height, width] = [grid.len(), grid[0].len()];

    loop {
        let mut made_progress = false;

        for i in 0..height {
            for j in 0..width {
                if grid[i][j] == O
                    && let Some(a) = deduce_trace_at(&grid, &[], [i, j])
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

fn deduce_unknown_traces_starting_from(
    grid: &[Vec<u8>],
    mut varcells: Vec<Varcell>,
    i_varcell: usize,
) -> Vec<Varcell> {
    assert_ne!(varcells[i_varcell][2], O);
    assert_ne!(varcells[i_varcell][2], W);
    let [height, width] = [grid.len(), grid[0].len()];
    let mut q: VecDeque<[usize; 2]> = VecDeque::from([varcell_crd(varcells[i_varcell])]);

    while let Some([i, j]) = q.pop_front() {
        for (guard_pred, adj_crd) in [
            (i != 0, [i.saturating_sub(1), j]),
            (j < width - 1, [i, j + 1]),
            (i < height - 1, [i + 1, j]),
            (j != 0, [i, j.saturating_sub(1)]),
        ] {
            if guard_pred
                && get_trace_at(grid, &varcells, adj_crd) == O
                && let Some(a) = deduce_trace_at(grid, &varcells, adj_crd)
            {
                let k = get_varcell_index(&varcells, adj_crd);
                varcells[k][2] = a;
                q.push_back(adj_crd);
            }
        }
    }

    varcells
}

fn own_cost(trace: u8) -> usize {
    match trace {
        O | W => 0,
        I => 2,
        H => 3,
        F => 5,
        T => 7,
        L => 11,
        J => 13,
        _ => unreachable!(),
    }
}

fn grid_cost(grid: &[Vec<u8>], varcells: &[Varcell]) -> usize {
    let [height, width] = [grid.len(), grid[0].len()];

    (0..height)
        .cartesian_product(0..width)
        .map(|(i, j)| {
            let cell = get_trace_at(grid, varcells, [i, j]);
            own_cost(cell) * (1 + i + 1000 * j)
        })
        .sum()
}

fn unknowns(grid: &[Vec<u8>]) -> Vec<Varcell> {
    grid.iter()
        .enumerate()
        .flat_map(|(i, row)| {
            row.iter()
                .enumerate()
                .filter(|(_, cell)| **cell == O)
                .map(|(j, &cell)| [i as u8, j as u8, cell])
                .collect::<Vec<_>>()
        })
        .collect()
}

fn get_trace_at(grid: &[Vec<u8>], varcells: &[Varcell], [i, j]: [usize; 2]) -> u8 {
    let needle = [i as u8, j as u8];

    match varcells.binary_search_by(|&[p, q, _]| [p, q].cmp(&needle)) {
        Ok(k) => varcells[k][2],
        Err(_) => grid[i][j],
    }
}

fn get_varcell_index(varcells: &[Varcell], [i, j]: [usize; 2]) -> usize {
    let needle = [i as u8, j as u8];

    varcells
        .binary_search_by(|&[p, q, _]| [p, q].cmp(&needle))
        .unwrap()
}

fn varcell_crd([i, j, _]: Varcell) -> [usize; 2] {
    [i as usize, j as usize]
}

fn possible_traces_at(grid: &[Vec<u8>], varcells: &[Varcell], [i, j]: [usize; 2]) -> Vec<u8> {
    let [height, width] = [grid.len(), grid[0].len()];
    let at = |crd: [usize; 2]| -> u8 { get_trace_at(grid, varcells, crd) };

    let conn = [
        i != 0 && matches!(at([i - 1, j]), I | T | F),
        j < width - 1 && matches!(at([i, j + 1]), H | J | T),
        i < height - 1 && matches!(at([i + 1, j]), I | J | L),
        j != 0 && matches!(at([i, j - 1]), H | F | L),
    ];

    let wall = [
        i == 0 || matches!(at([i - 1, j]), W | H | J | L),
        j >= width - 1 || matches!(at([i, j + 1]), W | I | L | F),
        i >= height - 1 || matches!(at([i + 1, j]), W | H | T | F),
        j == 0 || matches!(at([i, j - 1]), W | I | J | T),
    ];

    let rules = [
        (I, [1, 3], [0, 2]),
        (H, [0, 2], [1, 3]),
        (F, [0, 3], [1, 2]),
        (T, [0, 1], [2, 3]),
        (L, [2, 3], [0, 1]),
        (J, [1, 2], [0, 3]),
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

fn east_and_south_adjacent_trace_crds(trace: u8, [i, j]: [usize; 2]) -> Vec<[usize; 2]> {
    match trace {
        W => vec![],
        I => vec![[i + 1, j]],
        H => vec![[i, j + 1]],
        F => vec![[i, j + 1], [i + 1, j]],
        T => vec![[i + 1, j]],
        L => vec![[i, j + 1]],
        J => vec![],
        O => vec![],
        _ => unreachable!(),
    }
}

fn num_nontrivial_connected_components(grid: &[Vec<u8>], varcells: &[Varcell]) -> usize {
    let [height, width] = [grid.len(), grid[0].len()];
    let mut dsu = Dsu::new(height * width);

    for i in 0..height {
        for j in 0..width {
            let cell = get_trace_at(grid, varcells, [i, j]);

            for [p, q] in east_and_south_adjacent_trace_crds(cell, [i, j]) {
                dsu.merge(i * width + j, p * width + q);
            }
        }
    }

    dsu.groups().into_iter().filter(|g| g.len() > 1).count()
}

fn confirm_there_is_a_cycle(grid: &[Vec<u8>], varcells: &[Varcell]) -> bool {
    let [height, width] = [grid.len(), grid[0].len()];
    let mut dsu = Dsu::new(height * width);

    for i in 0..height {
        for j in 0..width {
            let u = i * width + j;
            let cell = get_trace_at(grid, varcells, [i, j]);

            for [p, q] in east_and_south_adjacent_trace_crds(cell, [i, j]) {
                let v = p * width + q;

                if dsu.leader(u) == dsu.leader(v) {
                    return true;
                }

                dsu.merge(u, v);
            }
        }
    }

    false
}

fn is_grid_possible(grid: &[Vec<u8>], varcells: &[Varcell]) -> bool {
    let [height, width] = [grid.len(), grid[0].len()];

    (0..height).cartesian_product(0..width).all(|(p, q)| {
        let cell = get_trace_at(grid, varcells, [p, q]);
        cell == O || cell == W || possible_traces_at(grid, varcells, [p, q]).contains(&cell)
    }) && (varcells.iter().all(|&[_, _, cell]| cell != O)
        || !confirm_there_is_a_cycle(grid, varcells))
}

fn discovery_branches_at(
    grid: &[Vec<u8>],
    varcells: &[Varcell],
    i_varcell: usize,
) -> Vec<Vec<Varcell>> {
    let mut result = vec![];

    for candidate in possible_traces_at(grid, varcells, varcell_crd(varcells[i_varcell])) {
        let mut sub = varcells.to_vec();
        sub[i_varcell][2] = candidate;
        sub = deduce_unknown_traces_starting_from(grid, sub, i_varcell);

        if is_grid_possible(grid, &sub) {
            result.push(sub);
        }
    }

    result
}

fn discover(grid: &[Vec<u8>], varcells: Vec<Varcell>) -> Option<Vec<Varcell>> {
    if let Some(i0) = varcells.iter().position(|vc| vc[2] == O) {
        for sub in discovery_branches_at(grid, &varcells, i0) {
            if let Some(sub_sub) = discover(grid, sub) {
                return Some(sub_sub);
            }
        }

        None
    } else if num_nontrivial_connected_components(grid, &varcells) == 1 {
        Some(varcells)
    } else {
        None
    }
}

fn print_grid(grid: &[Vec<u8>], varcells: &[Varcell]) {
    eprintln!();

    for i in 0..grid.len() {
        let s: String = (0..grid[0].len())
            .map(|j| get_trace_at(grid, varcells, [i, j]) as char)
            .collect();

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
    print_grid(&grid, &unknowns(&grid));
    println!("{}", grid_cost(&grid, &[]));

    let mut varcells = unknowns(&grid);
    varcells = discover(&grid, varcells).unwrap();
    print_grid(&grid, &varcells);
    println!("{}", grid_cost(&grid, &varcells));
}
