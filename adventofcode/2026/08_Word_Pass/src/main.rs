use std::{
    io::{BufRead, stdin},
    iter::successors,
};

const INDEX_ADDITION: usize = 100_000_000_000_000;

fn decode_prefixed_usize(prefix: &str, s: &str) -> usize {
    s.strip_prefix(prefix).unwrap().parse().unwrap()
}

fn kth_step(k: usize, mut s: String) -> String {
    let sub: String = s[k - 1..2 * k - 1].chars().rev().collect();
    s.push_str(&sub);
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
    let i_pw = decode_prefixed_usize("Password start: ", &lines[1]) - 1 + INDEX_ADDITION;
    let l_pw = decode_prefixed_usize("Password length: ", &lines[2]);

    let (warmup_steps, megaseed): (usize, String) =
        successors(Some((0, seed.to_string())), |(k, xs)| {
            (xs.len() < INDEX_ADDITION.isqrt()).then(|| (k + 1, kth_step(k + 1, xs.clone())))
        })
        .last()
        .unwrap();

    eprintln!("warmup_steps:{warmup_steps}");
}
