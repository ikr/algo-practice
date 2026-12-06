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

struct Layout {
    graph: Vec<Vec<usize>>,
}

impl Layout {
    fn a_corner_vertex(&self) -> usize {
        self.graph.iter().position(|vs| vs.len() == 2).unwrap()
    }

    fn empty_grid(&self, top_left_corner_vertex: usize) -> Grid {
        let a = self.graph.len().isqrt();
        let mut grid = vec![vec![usize::MAX; a]; a];
        grid[0][0] = top_left_corner_vertex;
        grid
    }

    fn extend_from(&self, mut grid: Grid, roco: [usize; 2]) -> Option<Grid> {
        let [i, j] = roco;
        assert_ne!(grid[i][j], usize::MAX);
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
    eprintln!("{:?}", layout.a_corner_vertex());
}
