use std::io::{BufRead, stdin};

const AZ: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn shortest_pattern(s: String) -> String {
    let xs: Vec<_> = s.chars().collect();
    let n = xs.len();

    'mloop: for m in 1..=n {
        let mut pat = vec!['?'; m];

        for (i, &x) in xs.iter().enumerate() {
            match pat[i % m] {
                '?' => pat[i % m] = x,
                y if x != '?' && y != x => continue 'mloop,
                _ => {}
            }
        }

        for y in &mut pat {
            if *y == '?' {
                *y = AZ[0];
            }
        }

        return pat.into_iter().collect();
    }

    unreachable!()
}

fn main() {
    let lines: Vec<String> = stdin().lock().lines().map(|line| line.unwrap()).collect();

    let result: usize = lines
        .into_iter()
        .map(|line| shortest_pattern(line).len())
        .sum();

    println!("{result}");
}
