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

    let mut commands: Vec<char> = program.chars().collect();
    let mut source = 'r';
    let mut result = 0;

    while !commands.is_empty() {
        let i0 = commands
            .iter()
            .enumerate()
            .max_by_key(|&(_, &c)| pat_distance(source, c))
            .unwrap()
            .0;

        result += pat_distance(source, commands[i0]);
        source = commands[i0];
        commands.swap_remove(i0);
    }

    println!("{result}");
}
