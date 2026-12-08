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
            (xs.len() < 4 * INDEX_ADDITION.isqrt()).then(|| (k + 1, kth_step(k + 1, xs.clone())))
        })
        .last()
        .unwrap();

    eprintln!(
        "warmup_steps:{warmup_steps} megaseed_length:{}",
        megaseed.len()
    );

    let m = megaseed.len();
    let block_index = (1..=4 * m)
        .take_while(|k| m + (k * k + k) / 2 < i_pw)
        .last()
        .unwrap()
        + 1;

    eprintln!("block_index:{block_index}");

    let offset_in_block = i_pw - m - ((block_index - 1).pow(2) + block_index - 1) / 2;
    eprintln!("offset_in_block:{offset_in_block}");

    let ib = block_index;
    let xs: String = megaseed[ib - 1..2 * ib - 1].chars().rev().collect();
    let result = xs[offset_in_block..offset_in_block + l_pw].to_string();
    println!("{result}");

    // let i0 = 2 * block_index - 2 - offset_in_block - l_pw;
    // let result: String = megaseed[i0..i0 + l_pw].chars().rev().collect();
    // println!("{result}");
}
