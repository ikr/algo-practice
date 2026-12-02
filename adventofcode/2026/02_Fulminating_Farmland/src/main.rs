use std::collections::hash_map::Entry;

use itertools::Itertools;
use proconio::input;

const PATTERN: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn pat_distance(x: char, y: char) -> usize {
    let ix = PATTERN.iter().position(|&c| c == x).unwrap();
    let iy = PATTERN.iter().position(|&c| c == y).unwrap();

    if ix < iy {
        iy - ix
    } else {
        PATTERN.len() - ix + iy
    }
}

fn main() {
    input! {
        program: String,
    }

    let mut fqs = program.chars().counts();
    let mut source = 'r';
    let mut result = 0;

    while !fqs.is_empty() {
        let target = *fqs
            .keys()
            .max_by_key(|&&k| pat_distance(source, k))
            .unwrap();

        if let Entry::Occupied(mut e) = fqs.entry(target) {
            *e.get_mut() -= 1;

            if *e.get() == 0 {
                e.remove();
            }
        }

        result += pat_distance(source, target);
        source = target;
    }

    println!("{result}");
}
