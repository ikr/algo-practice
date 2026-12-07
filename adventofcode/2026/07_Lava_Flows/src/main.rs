use std::io::{BufRead, stdin};

#[derive(Clone, Debug)]
enum Fact {
    Loc(String, [i32; 2]),
    Delta(String, [i32; 2], String),
    Betw(String, String, String),
}

fn decode_crd(s: &str) -> [i32; 2] {
    s.split(',')
        .map(|a| a.parse().unwrap())
        .collect::<Vec<_>>()
        .try_into()
        .unwrap()
}

fn decode_fact(s: String) -> Fact {
    let words: Vec<_> = s.split_whitespace().collect();
    let id = words[0].to_string();

    match [words[1], words[2]] {
        ["is", "at"] => Fact::Loc(id, decode_crd(words[3])),
        ["is", "between"] => Fact::Betw(id, words[3].to_string(), words[5].to_string()),
        ["is", _] => Fact::Delta(id, decode_crd(words[2]), words[4].to_string()),
        _ => unreachable!(),
    }
}

fn main() {
    let lines: Vec<String> = stdin().lock().lines().map(|line| line.unwrap()).collect();
    let facts: Vec<_> = lines.into_iter().map(decode_fact).collect();
    eprintln!("{facts:?}");
}
