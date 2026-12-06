use itertools::Itertools;
use std::io::{BufRead, stdin};

type Grid = Vec<Vec<usize>>;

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

fn adjacent_in_grid(height: usize, width: usize, roco: [usize; 2]) -> Vec<[usize; 2]> {
    const DIRS: [[isize; 2]; 4] = [[-1, 0], [0, 1], [1, 0], [0, -1]];
    let [i, j] = roco;

    DIRS.into_iter()
        .filter_map(|[di, dj]| {
            let ni = i.checked_add_signed(di)?;
            let nj = j.checked_add_signed(dj)?;
            (ni < height && nj < width).then_some([ni, nj])
        })
        .collect()
}

fn crd_of<T: PartialEq>(grid: &[Vec<T>], needle: T) -> [usize; 2] {
    for (i, row) in grid.iter().enumerate() {
        for (j, cell) in row.iter().enumerate() {
            if *cell == needle {
                return [i, j];
            }
        }
    }

    unreachable!()
}

struct Layout {
    graph: Vec<Vec<usize>>,
}

impl Layout {
    fn a_corner_vertex(&self) -> usize {
        let corners: Vec<_> = self
            .graph
            .iter()
            .enumerate()
            .filter_map(|(i, vs)| (vs.len() == 2).then_some(i))
            .collect();

        corners[2]
    }

    fn empty_grid(&self, top_left_corner_vertex: usize) -> Grid {
        let a = self.graph.len().isqrt();
        let mut grid = vec![vec![usize::MAX; a]; a];
        grid[0][0] = top_left_corner_vertex;
        grid
    }

    fn extend_from(&self, grid: Grid, roco: [usize; 2]) -> Option<Grid> {
        let [i, j] = roco;
        assert_ne!(grid[i][j], usize::MAX);
        let grid_side_length = grid.len();

        let mut vs_to_assign = self.graph[grid[i][j]].clone();
        let mut targets = adjacent_in_grid(grid_side_length, grid_side_length, roco);

        let already_assigned_vs: Vec<_> = vs_to_assign
            .iter()
            .copied()
            .filter(|&u| targets.iter().any(|&[i, j]| grid[i][j] == u))
            .collect();

        for av in already_assigned_vs {
            vs_to_assign.retain(|&v| v != av);
            targets.retain(|&[i, j]| grid[i][j] != av);
        }

        let n = vs_to_assign.len();
        if n != targets.len() {
            return None;
        }

        'perm: for vs in vs_to_assign.into_iter().permutations(n) {
            let mut sub_grid = grid.clone();

            for (v, &[i, j]) in vs.into_iter().zip(targets.iter()) {
                if grid[i][j] == usize::MAX {
                    sub_grid[i][j] = v;
                } else if grid[i][j] != v {
                    continue 'perm;
                }
            }

            for &[i, j] in &targets {
                if let Some(sub_sub_grid) = self.extend_from(sub_grid.clone(), [i, j]) {
                    sub_grid = sub_sub_grid;
                } else {
                    continue 'perm;
                }
            }

            return Some(sub_grid);
        }

        None
    }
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

    let capacity_for_lights = distinct_vs.into_iter().max().unwrap() + 1;

    let graph =
        adjacencies
            .into_iter()
            .fold(vec![vec![]; capacity_for_lights], |mut agg, (u, vs)| {
                for v in vs {
                    agg[u].push(v);
                    agg[v].push(u);
                }

                agg
            });

    let layout = Layout { graph };

    let grid = layout
        .extend_from(layout.empty_grid(layout.a_corner_vertex()), [0, 0])
        .unwrap();

    for u in [1, 2, 3] {
        eprintln!("{u} at {:?}", crd_of(&grid, u));
    }

    let dro = 20;
    let dco = 26;
    let [i0, j0] = crd_of(&grid, 0);
    println!("{},{}", i0 + dro, j0 + dco);
}
