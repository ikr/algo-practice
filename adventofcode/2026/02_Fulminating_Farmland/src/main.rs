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

    let result = program
        .chars()
        .fold(('r', 0), |(source, total), target| {
            (target, total + pat_distance(source, target))
        })
        .1;

    println!("{result}");
}
