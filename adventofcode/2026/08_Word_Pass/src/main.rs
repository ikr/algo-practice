use std::io::{BufRead, stdin};

fn decode_prefixed_usize(prefix: &str, s: &str) -> usize {
    s.strip_prefix(prefix).unwrap().parse().unwrap()
}

fn kth_step(k: usize, mut s: String) -> String {
    let sub: String = s[k - 1..2 * k - 1].chars().rev().collect();
    s.extend(sub.chars());
    s
}

fn main() {
    let lines: [String; 3] = stdin()
        .lock()
        .lines()
        .map(|line| line.unwrap())
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();

    let seed = lines[0].strip_prefix("Seed: ").unwrap();
    let i_pw = decode_prefixed_usize("Password start: ", &lines[1]) - 1;
    let l_pw = decode_prefixed_usize("Password length: ", &lines[2]);

    let mut xs = seed.to_string();
    for i in 1..999999 {
        xs = kth_step(i, xs);

        if xs.len() >= i_pw + l_pw {
            break;
        }
    }

    let result = &xs[i_pw..i_pw + l_pw];
    eprintln!("{result}");
}
