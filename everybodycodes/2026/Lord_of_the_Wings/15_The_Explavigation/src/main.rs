use itertools::Itertools;
use std::{
    collections::{HashMap, HashSet, VecDeque},
    io::{BufRead, stdin},
    iter::once,
};

const INF: u16 = 55_555;
const TARGET_NUM_DEPOSITS: usize = 202620262026;
const WARMUP_NUM_DEPOSITS: usize = 2000;
const STABILIZATION_NUM_DEPOSITS: usize = 1000;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
struct Crd(i8, i8);

impl Crd {
    fn from_indices(ro: usize, co: usize) -> Crd {
        Crd(ro as i8, co as i8)
    }
}

impl std::ops::Add<Crd> for Crd {
    type Output = Crd;

    fn add(self, o: Crd) -> Crd {
        Crd(self.0 + o.0, self.1 + o.1)
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Dir {
    N,
    E,
    S,
    W,
}

impl Dir {
    fn all() -> [Dir; 4] {
        [Dir::N, Dir::E, Dir::S, Dir::W]
    }

    fn from_id(id: usize) -> Dir {
        match id {
            0 => Dir::N,
            1 => Dir::E,
            2 => Dir::S,
            3 => Dir::W,
            _ => unreachable!(),
        }
    }

    fn id(self) -> usize {
        match self {
            Dir::N => 0,
            Dir::E => 1,
            Dir::S => 2,
            Dir::W => 3,
        }
    }

    fn delta(self) -> Crd {
        match self {
            Dir::N => Crd(-1, 0),
            Dir::E => Crd(0, 1),
            Dir::S => Crd(1, 0),
            Dir::W => Crd(0, -1),
        }
    }

    fn opposite(self) -> Dir {
        match self {
            Dir::N => Dir::S,
            Dir::E => Dir::W,
            Dir::S => Dir::N,
            Dir::W => Dir::E,
        }
    }
}

struct Maze {
    height: i8,
    width: i8,
    source: Crd,
    sink: Crd,
    walls: HashSet<Crd>,
    deposits: Vec<Crd>,
}

impl Maze {
    fn new(grid: Vec<Vec<char>>) -> Self {
        let crd_of = |a: char| -> Crd {
            for (i, row) in grid.iter().enumerate() {
                for (j, &cell) in row.iter().enumerate() {
                    if cell == a {
                        return Crd::from_indices(i, j);
                    }
                }
            }
            unreachable!()
        };

        let (walls, deposits) =
            grid.iter()
                .enumerate()
                .fold((HashSet::new(), vec![]), |(mut ws, mut ds), (i, row)| {
                    for (j, &cell) in row.iter().enumerate() {
                        match cell {
                            '#' => {
                                ws.insert(Crd::from_indices(i, j));
                            }
                            '@' => {
                                ds.push(Crd::from_indices(i, j));
                            }
                            _ => {}
                        };
                    }
                    (ws, ds)
                });

        Self {
            height: grid.len() as i8,
            width: grid[0].len() as i8,
            source: crd_of('S'),
            sink: crd_of('E'),
            walls,
            deposits,
        }
    }

    fn in_bounds(&self, crd: Crd) -> bool {
        0 <= crd.0 && crd.0 < self.height && 0 <= crd.1 && crd.1 < self.width
    }

    fn adjacent(&self, u: (Crd, Dir)) -> Vec<(Crd, Dir)> {
        let (u_crd, u_dir) = u;

        let possible_directions: Vec<_> = Dir::all()
            .into_iter()
            .filter(|&x| x != u_dir.opposite())
            .collect();

        possible_directions
            .into_iter()
            .filter_map(|v_dir| {
                let v_crd = u_crd + v_dir.delta();
                (self.in_bounds(v_crd) && !self.walls.contains(&v_crd)).then_some((v_crd, v_dir))
            })
            .collect()
    }

    fn immediate_distances_from(&self, u0: (Crd, Dir)) -> HashMap<(Crd, Dir), u16> {
        assert!(!self.walls.contains(&u0.0));
        assert!(self.in_bounds(u0.0));

        let mut dist: HashMap<(Crd, Dir), u16> = HashMap::from([(u0, 0)]);
        let mut q: VecDeque<(Crd, Dir)> = VecDeque::from([u0]);

        while let Some(u) = q.pop_front() {
            for v in self.adjacent(u) {
                if !dist.contains_key(&v) {
                    dist.insert(v, *dist.get(&u).unwrap() + 1);

                    if !self.deposits.contains(&v.0) {
                        q.push_back(v);
                    }
                }
            }
        }

        dist
    }
}

#[derive(Clone)]
struct Optimizer {
    target_num_deposits: usize,
    source: (Crd, Dir),
    vs: Vec<Crd>,
    immediate_distances: HashMap<(Crd, Dir, Crd, Dir), u16>,
}

impl Optimizer {
    fn distance(&self, u: (Crd, Dir), v: (Crd, Dir)) -> u16 {
        let (u_crd, u_dir) = u;
        let (v_crd, v_dir) = v;

        *self
            .immediate_distances
            .get(&(u_crd, u_dir, v_crd, v_dir))
            .unwrap_or(&INF)
    }

    fn traced_path_distance(&self, path: &[[usize; 2]]) -> u16 {
        self.distance(self.source, (self.vs[path[0][0]], Dir::from_id(path[0][1])))
            + path
                .iter()
                .array_windows()
                .map(|[&a, &b]| {
                    let [j, k] = a;
                    let [jj, kk] = b;
                    self.distance(
                        (self.vs[j], Dir::from_id(k)),
                        (self.vs[jj], Dir::from_id(kk)),
                    )
                })
                .sum::<u16>()
    }

    fn traced_cycle_distance(&self, cycle: &[[usize; 2]]) -> u16 {
        cycle
            .iter()
            .circular_array_windows()
            .map(|[&a, &b]| {
                let [j, k] = a;
                let [jj, kk] = b;
                self.distance(
                    (self.vs[j], Dir::from_id(k)),
                    (self.vs[jj], Dir::from_id(kk)),
                )
            })
            .sum()
    }

    #[allow(clippy::type_complexity)]
    fn min_time_to_collect_deposits_with_a_trace(
        &self,
    ) -> (u16, Vec<Vec<[Option<[usize; 2]>; 4]>>) {
        let n = self.vs.len();

        // DP state S(i, j, k) is the minimal time to collect i deposits ending up
        // at the coordinate vs[j] facing in the direction k.
        let mut state = vec![[INF; 4]; n];

        let mut trace: Vec<Vec<[Option<[usize; 2]>; 4]>> =
            vec![vec![[None; 4]; n]; self.target_num_deposits + 1];

        for (j, &v) in self.vs.iter().enumerate() {
            for (k, d) in Dir::all().into_iter().enumerate() {
                trace[1][j][k] = Some([j, k]);
                state[j][k] = self.distance(self.source, (v, d));
            }
        }

        #[allow(clippy::needless_range_loop)]
        for i in 2..=self.target_num_deposits {
            let mut new_state = vec![[INF; 4]; n];

            for j in 0..n - 1 {
                for (k, &time_for_dir) in state[j].iter().enumerate() {
                    if time_for_dir < INF {
                        for jj in 0..n - 1 {
                            for (kk, new_time_for_dir) in new_state[jj].iter_mut().enumerate() {
                                if !(j == jj && k == kk)
                                    && let w = self.distance(
                                        (self.vs[j], Dir::from_id(k)),
                                        (self.vs[jj], Dir::from_id(kk)),
                                    )
                                    && w < INF
                                {
                                    if time_for_dir + w < *new_time_for_dir {
                                        trace[i][jj][kk] = Some([j, k]);
                                    }

                                    *new_time_for_dir = (*new_time_for_dir).min(time_for_dir + w);
                                }
                            }
                        }
                    }
                }
            }

            state = new_state;
        }

        for j in 0..n - 1 {
            for k in 0..4 {
                let w = self.distance((self.vs[j], Dir::from_id(k)), (self.vs[n - 1], Dir::E));

                if w < INF {
                    if state[j][k] + w < state[n - 1][Dir::E.id()] {
                        trace[self.target_num_deposits][n - 1][Dir::E.id()] = Some([j, k]);
                    }

                    state[n - 1][Dir::E.id()] = state[n - 1][Dir::E.id()].min(state[j][k] + w);
                }
            }
        }

        (state[n - 1][Dir::E.id()], trace)
    }
}

fn tail_period<T: PartialEq>(xs: &[T]) -> Option<usize> {
    const MARKER_SIZE: usize = 32;
    let marker = xs.last_chunk::<MARKER_SIZE>()?;

    xs.windows(MARKER_SIZE)
        .rev()
        .skip(1)
        .position(|w| w == marker)
        .map(|p| p + 1)
}

fn main() {
    let grid: Vec<Vec<char>> = stdin()
        .lock()
        .lines()
        .map(|line| line.unwrap().chars().collect())
        .collect();

    let maze = Maze::new(grid);

    let sources: Vec<(Crd, Dir)> = once(maze.source)
        .chain(maze.deposits.iter().copied())
        .flat_map(|u| {
            Dir::all()
                .into_iter()
                .map(|dir| (u, dir))
                .collect::<Vec<_>>()
        })
        .collect();

    let immediate_distances: HashMap<(Crd, Dir, Crd, Dir), u16> =
        sources
            .into_iter()
            .fold(HashMap::new(), |mut agg, (u_crd, u_dir)| {
                for ((v_crd, v_dir), w) in maze.immediate_distances_from((u_crd, u_dir)) {
                    agg.insert((u_crd, u_dir, v_crd, v_dir), w);
                }

                agg
            });

    let opt = Optimizer {
        target_num_deposits: WARMUP_NUM_DEPOSITS,
        source: (maze.source, Dir::E),

        vs: maze
            .deposits
            .iter()
            .copied()
            .chain(once(maze.sink))
            .collect(),

        immediate_distances,
    };

    let (_, trace) = opt.min_time_to_collect_deposits_with_a_trace();
    let n = opt.vs.len();
    let mut route: Vec<[usize; 2]> = vec![[n - 1, Dir::E.id()]];

    for cur in trace.into_iter().rev() {
        let [j, k] = *route.last().unwrap();
        let a = cur[j][k].unwrap();

        if a == [j, k] {
            break;
        }

        route.push(a);
    }

    route.reverse();
    let pre = route[..WARMUP_NUM_DEPOSITS - STABILIZATION_NUM_DEPOSITS].to_vec();
    let pre_distance = opt.traced_path_distance(&pre) as usize;
    let deposits_period = tail_period(&pre).unwrap();
    dbg!(deposits_period);
    let deposits_pattern: Vec<_> = pre.rchunks(deposits_period).next().unwrap().to_vec();
    let deposits_pattern_distance = opt.traced_cycle_distance(&deposits_pattern) as usize;

    let deposit_pattern_repeats =
        (TARGET_NUM_DEPOSITS - pre.len() - STABILIZATION_NUM_DEPOSITS) / deposits_period;

    let [j0, k0] = *deposits_pattern.last().unwrap();
    let mut post_distance = usize::MAX;

    for dir0 in Dir::all()
        .into_iter()
        .filter(|&d| d != Dir::from_id(k0).opposite())
    {
        let opt = Optimizer {
            target_num_deposits: TARGET_NUM_DEPOSITS - pre.len() + 1
                - deposit_pattern_repeats * deposits_period,

            source: (opt.vs[j0], dir0),
            ..opt.clone()
        };

        post_distance =
            post_distance.min(opt.min_time_to_collect_deposits_with_a_trace().0 as usize);
    }

    let result: usize =
        pre_distance + deposit_pattern_repeats * deposits_pattern_distance + post_distance;

    println!("{result}");
}
