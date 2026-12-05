use itertools::Itertools;
use std::{
    collections::{HashSet, VecDeque},
    io::{Read, stdin},
};

#[derive(Clone, Copy, Debug)]
enum Op {
    Const(u64),
    Mul(u64),
    Div(u64),
    Repl(u64, u64),
    Oct,
    Bksp,
}

impl Op {
    fn apply(self, x: u64) -> u64 {
        match self {
            Op::Const(a) => x * 10 + a,
            Op::Mul(a) => x * a,
            Op::Div(a) => x / a,
            Op::Repl(a, b) => x
                .to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse()
                .unwrap(),
            Op::Oct => format!("{:o}", x).parse().unwrap(),
            Op::Bksp => x / 10,
        }
    }
}

fn decode_button_op(s: &str) -> Op {
    let inner = s
        .strip_prefix('[')
        .and_then(|t| t.strip_suffix(']'))
        .unwrap();

    match inner.chars().next().unwrap() {
        '*' => Op::Mul(inner.strip_prefix('*').unwrap().parse().unwrap()),
        '/' => Op::Div(inner.strip_prefix('/').unwrap().parse().unwrap()),
        'o' => Op::Oct,
        'b' => Op::Bksp,
        _ if let Some([x, y]) = inner
            .split("->")
            .map(|t| t.parse::<u64>().unwrap())
            .collect_array() =>
        {
            Op::Repl(x, y)
        }
        _ => Op::Const(inner.parse().unwrap()),
    }
}

fn main() {
    let mut input_buffer = String::new();
    stdin().read_to_string(&mut input_buffer).unwrap();

    let ops: Vec<_> = input_buffer
        .split_whitespace()
        .map(decode_button_op)
        .collect();

    let mut seen: HashSet<u64> = HashSet::new();
    let mut q: VecDeque<u64> = VecDeque::from([0]);

    while let Some(x) = q.pop_front() {
        seen.insert(x);

        for &op in &ops {
            let y = op.apply(x);

            if y < 10_000 && !seen.contains(&y) {
                q.push_back(y);
            }
        }
    }

    let result: u64 = seen.into_iter().sum();
    println!("{result}");
}
