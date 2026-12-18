use ac_library::Dsu;
use itertools::Itertools;
use std::{
    collections::{BTreeSet, HashMap, HashSet, VecDeque},
    io::{BufRead, stdin},
    iter::once,
    time::Instant,
};

type Crd = [i8; 2];
type Grp = Vec<Crd>;

const ADJ_DELTAS: [Crd; 4] = [[-1, 0], [0, 1], [1, 0], [0, -1]];

fn crd_add([i, j]: Crd, [p, q]: Crd) -> Crd {
    [i + p, j + q]
}

fn crd_opposite_vector([i, j]: Crd) -> Crd {
    [-i, -j]
}

fn manhattan_distance([i, j]: Crd, [p, q]: Crd) -> u64 {
    i.abs_diff(j) as u64 + p.abs_diff(q) as u64
}

fn chebyshev_distance(a: &[Crd], b: &[Crd]) -> u64 {
    a.iter()
        .zip(b)
        .map(|(&u, &v)| manhattan_distance(u, v))
        .max()
        .unwrap()
}

#[derive(Debug)]
struct Maze {
    passages: HashSet<Crd>,
    robots_initial: Vec<Crd>,
    shelters: Vec<Crd>,
}

impl Maze {
    fn new(grid: Vec<Vec<char>>) -> Self {
        let rocos_of = |kind: char| -> Vec<[usize; 2]> {
            grid.iter()
                .enumerate()
                .flat_map(|(i, row)| {
                    row.iter()
                        .enumerate()
                        .filter_map(|(j, &cell)| (cell == kind).then_some([i, j]))
                        .collect::<Vec<_>>()
                })
                .collect()
        };

        let robot_rocos = rocos_of('@');
        let shelter_rocos = rocos_of('S');

        let shelter_for_robot = |robot_roco: [usize; 2]| -> [usize; 2] {
            let [height, width] = [grid.len(), grid[0].len()];
            let mut dsu = Dsu::new(height * width);

            for (i, row) in grid.iter().enumerate() {
                for (j, &cell) in row.iter().enumerate() {
                    if cell != '#' {
                        for (pred, [p, q]) in
                            [(j < width - 1, [i, j + 1]), (i < height - 1, [i + 1, j])]
                        {
                            if pred && grid[p][q] != '#' {
                                dsu.merge(i * width + j, p * width + q);
                            }
                        }
                    }
                }
            }

            let [i, j] = robot_roco;
            let result: Vec<_> = shelter_rocos
                .iter()
                .copied()
                .filter(|&[p, q]| dsu.leader(p * width + q) == dsu.leader(i * width + j))
                .collect();

            assert_eq!(result.len(), 1);
            result[0]
        };

        let roco_to_crd = |[i, j]: [usize; 2]| -> Crd { [i as i8, j as i8] };

        let (robots_initial, shelters): (Vec<_>, Vec<_>) = robot_rocos
            .into_iter()
            .map(|robot_roco| {
                (
                    roco_to_crd(robot_roco),
                    roco_to_crd(shelter_for_robot(robot_roco)),
                )
            })
            .unzip();

        let passages: HashSet<Crd> = grid
            .into_iter()
            .enumerate()
            .flat_map(|(i, row)| {
                row.into_iter()
                    .enumerate()
                    .filter_map(|(j, cell)| (cell != '#').then_some(roco_to_crd([i, j])))
                    .collect::<HashSet<Crd>>()
            })
            .collect();

        Self {
            passages,
            robots_initial,
            shelters,
        }
    }

    fn move_robot_grp_by_delta(&self, grp: &[Crd], delta: Crd) -> Grp {
        grp.iter()
            .map(|crd| {
                assert!(self.passages.contains(crd));
                let crd_prime = crd_add(*crd, delta);

                if self.passages.contains(&crd_prime) {
                    crd_prime
                } else {
                    *crd
                }
            })
            .collect()
    }

    fn robot_adjacent(&self, grp: &[Crd]) -> Vec<Grp> {
        ADJ_DELTAS
            .iter()
            .map(|&delta| self.move_robot_grp_by_delta(grp, delta))
            .collect()
    }

    fn move_shelter_grp_by_delta(&self, grp: &[Crd], delta: Crd) -> Vec<Grp> {
        let delta_possible_indices: Vec<usize> = grp
            .iter()
            .enumerate()
            .filter_map(|(i, &crd)| self.passages.contains(&crd_add(crd, delta)).then_some(i))
            .collect();

        let odelta = crd_opposite_vector(delta);

        let delta_opposite_blocked_indices: Vec<usize> = grp
            .iter()
            .enumerate()
            .filter_map(|(i, &crd)| (!self.passages.contains(&crd_add(crd, odelta))).then_some(i))
            .collect();

        let (var_indices, simple_indices): (Vec<_>, Vec<_>) = delta_possible_indices
            .into_iter()
            .partition(|i| delta_opposite_blocked_indices.contains(&i));

        let mut proto = grp.to_vec();
        for i in simple_indices {
            proto[i] = crd_add(proto[i], delta);
        }

        var_indices
            .into_iter()
            .powerset()
            .map(|vss_indices| {
                let mut result = proto.clone();

                for i in vss_indices {
                    result[i] = crd_add(result[i], delta);
                }

                result
            })
            .collect()
    }

    fn shelter_adjacent(&self, grp: &[Crd]) -> Vec<Grp> {
        ADJ_DELTAS
            .iter()
            .flat_map(|&delta| self.move_shelter_grp_by_delta(grp, delta))
            .collect()
    }

    fn min_steps_to_safety_bfs(&self) -> u64 {
        let mut st: HashMap<Grp, u64> = HashMap::from([(self.robots_initial.clone(), 0)]);
        let mut q: VecDeque<Grp> = VecDeque::from([self.robots_initial.clone()]);

        while let Some(u) = q.pop_front() {
            for v in self.robot_adjacent(&u) {
                if !st.contains_key(&v) {
                    let w = *st.get(&u).unwrap();

                    if v == self.shelters {
                        return w + 1;
                    }

                    st.insert(v.clone(), w + 1);
                    q.push_back(v);
                }
            }
        }

        unreachable!()
    }

    fn expand_bibfs(
        &self,
        q: &mut VecDeque<Grp>,
        dist_self: &mut HashMap<Grp, u64>,
        dist_other: &HashMap<Grp, u64>,
        inverse: bool,
    ) -> Option<u64> {
        for _ in 0..q.len() {
            if let Some(u) = q.pop_front() {
                let d = dist_self[&u];

                for v in if inverse {
                    self.shelter_adjacent(&u)
                } else {
                    self.robot_adjacent(&u)
                } {
                    if dist_self.contains_key(&v) {
                        continue;
                    }

                    dist_self.insert(v.clone(), d + 1);

                    if let Some(w) = dist_other.get(&v) {
                        return Some(d + 1 + w);
                    }

                    q.push_back(v);
                }
            }
        }

        None
    }

    fn min_steps_to_safety_bibfs(&self) -> u64 {
        let mut r_dist: HashMap<Grp, u64> = HashMap::from([(self.robots_initial.clone(), 0)]);
        let mut s_dist: HashMap<Grp, u64> = HashMap::from([(self.shelters.clone(), 0)]);

        let mut rq: VecDeque<Grp> = VecDeque::from([self.robots_initial.clone()]);
        let mut sq: VecDeque<Grp> = VecDeque::from([self.shelters.clone()]);

        while !rq.is_empty() && !sq.is_empty() {
            if rq.len() <= sq.len() {
                if let Some(result) = self.expand_bibfs(&mut rq, &mut r_dist, &s_dist, false) {
                    return result;
                }
            } else {
                if let Some(result) = self.expand_bibfs(&mut sq, &mut s_dist, &r_dist, true) {
                    return result;
                }
            }
        }

        unreachable!()
    }

    fn min_steps_to_safety_astar(&self) -> u64 {
        let mut st: HashMap<Grp, u64> = HashMap::from([(self.robots_initial.clone(), 0)]);
        let mut fr: BTreeSet<(u64, Grp)> = BTreeSet::from([(0, self.robots_initial.clone())]);

        while let Some((_, u)) = fr.pop_first() {
            if u == self.shelters {
                return *st.get(&u).unwrap();
            }

            for v in self.robot_adjacent(&u) {
                if (st.contains_key(&v) && st[&u] + 1 < st[&v]) || !st.contains_key(&v) {
                    if st.contains_key(&v) {
                        fr.remove(&(st[&v] + chebyshev_distance(&v, &self.shelters), v.clone()));
                    }

                    st.insert(v.clone(), st[&u] + 1);
                    fr.insert((st[&v] + chebyshev_distance(&v, &self.shelters), v));
                }
            }
        }

        unreachable!()
    }
}

fn main() {
    let lines: Vec<String> = once(String::new())
        .chain(stdin().lock().lines().map(|line| line.unwrap()))
        .chain(once(String::new()))
        .collect();

    let split_indices: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter_map(|(i, line)| line.is_empty().then_some(i))
        .collect();

    let grids: Vec<Vec<Vec<char>>> = split_indices
        .into_iter()
        .array_windows()
        .map(|[i, j]| {
            lines[i + 1..j]
                .iter()
                .map(|line| line.chars().collect::<Vec<_>>())
                .collect::<Vec<_>>()
        })
        .collect();

    let mazes: Vec<Maze> = grids.into_iter().map(Maze::new).collect();

    // for i in [0, 2, 3, 4] {
    //     let a_start = Instant::now();
    //     let a = mazes[i].min_steps_to_safety_astar();
    //     eprint!("A*:{a} in {:?}", a_start.elapsed());

    //     let b_start = Instant::now();
    //     let b = mazes[i].min_steps_to_safety_bfs();
    //     eprint!(" / BFS:{b} in {:?}", b_start.elapsed());

    //     let c_start = Instant::now();
    //     let c = mazes[i].min_steps_to_safety_bibfs();
    //     eprintln!(" / BiBFS:{c} in {:?}", c_start.elapsed());
    // }

    let result: Vec<_> = mazes
        .into_iter()
        .map(|maze| maze.min_steps_to_safety_bibfs())
        .collect();

    eprintln!("\n{result:?}");
    println!("{}", result.into_iter().product::<u64>());
}
