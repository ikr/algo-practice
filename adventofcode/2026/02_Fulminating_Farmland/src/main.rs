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

        fqs.entry(target).and_modify(|f| *f -= 1);
        if let Some(0) = fqs.get(&target) {
            fqs.remove(&target);
        }

        result += pat_distance(source, target);
        source = target;
    }

    println!("{result}");
}
