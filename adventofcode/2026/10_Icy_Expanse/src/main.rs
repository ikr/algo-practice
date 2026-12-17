use ac_library::Dsu;
use itertools::Itertools;
use std::{
    collections::{HashMap, HashSet, VecDeque},
    io::{BufRead, stdin},
    iter::once,
};

type Crd = [i8; 2];
type Grp = Vec<Crd>;

const ADJ_DELTAS: [Crd; 4] = [[-1, 0], [0, 1], [1, 0], [0, -1]];

fn crd_add([i, j]: Crd, [p, q]: Crd) -> Crd {
    [i + p, j + q]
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

    fn move_grp_by_delta(&self, grp: &[Crd], delta: Crd) -> Grp {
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

    fn adjacent(&self, grp: &[Crd]) -> Vec<Grp> {
        ADJ_DELTAS
            .iter()
            .map(|&delta| self.move_grp_by_delta(grp, delta))
            .collect()
    }

    fn min_steps_to_safety(&self) -> usize {
        let mut st: HashMap<Grp, usize> = HashMap::from([(self.robots_initial.clone(), 0)]);
        let mut q: VecDeque<Grp> = VecDeque::from([self.robots_initial.clone()]);

        while let Some(u) = q.pop_front() {
            for v in self.adjacent(&u) {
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

    let result: Vec<_> = mazes
        .into_iter()
        .map(|maze| maze.min_steps_to_safety())
        .collect();

    eprintln!("{result:?}");
    println!("{}", result.into_iter().product::<usize>());
}
