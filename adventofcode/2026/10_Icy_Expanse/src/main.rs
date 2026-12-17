use ac_library::Dsu;
use itertools::Itertools;
use std::{
    collections::HashSet,
    io::{BufRead, stdin},
    iter::once,
};

type Crd = [i8; 2];

#[derive(Debug)]
struct Maze {
    passages: HashSet<Crd>,
    robots: Vec<Crd>,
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

        let (robots, shelters): (Vec<_>, Vec<_>) = robot_rocos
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
            robots,
            shelters,
        }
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
    eprintln!("{:?}", mazes[0]);
}
