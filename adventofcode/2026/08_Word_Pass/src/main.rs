use std::io::{BufRead, stdin};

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

    let m_limit = 4 * INDEX_ADDITION.isqrt();
    let mut warmup_steps = 0;
    let mut megaseed = seed.to_string();

    while megaseed.len() < m_limit {
        warmup_steps += 1;
        megaseed = kth_step(warmup_steps, megaseed);
    }

    let m = seed.len();
    eprintln!(
        "warmup_steps:{warmup_steps} megaseed-length:{}",
        megaseed.len()
    );
    let bi = (1..=usize::MAX)
        .find(|k| m + (k * k + k) / 2 > i_pw)
        .unwrap();
    eprintln!("block-index:{bi}");

    let offset_in_block = i_pw - m - ((bi - 1).pow(2) + bi - 1) / 2;
    eprintln!("offset_in_block:{offset_in_block}");

    let mut xs: String = megaseed[bi - 1..2 * bi - 1].chars().rev().collect();
    let ys: String = megaseed[bi..2 * (bi + 1) - 1].chars().rev().collect();
    let zs: String = megaseed[bi + 1..2 * (bi + 2) - 1].chars().rev().collect();
    xs.push_str(&ys);
    xs.push_str(&zs);

    let result = xs[offset_in_block..offset_in_block + l_pw].to_string();
    println!("{result}");
}
