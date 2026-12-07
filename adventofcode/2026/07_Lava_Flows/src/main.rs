use nalgebra::{DMatrix, DVector};
use std::io::{BufRead, stdin};

type Crd = [i32; 2];

#[derive(Clone, Debug)]
enum Fact {
    Loc(String, Crd),
    Delta(String, Crd, String),
    Betw(String, String, String),
}

fn decode_crd(s: &str) -> Crd {
    s.split(',')
        .map(|a| a.parse().unwrap())
        .collect::<Vec<_>>()
        .try_into()
        .unwrap()
}

fn decode_fact(s: String) -> Fact {
    let words: Vec<_> = s.split_whitespace().collect();
    let name = words[0].to_string();

    match [words[1], words[2]] {
        ["is", "at"] => Fact::Loc(name, decode_crd(words[3])),
        ["is", "between"] => Fact::Betw(name, words[3].to_string(), words[5].to_string()),
        ["is", _] => Fact::Delta(name, decode_crd(words[2]), words[4].to_string()),
        _ => unreachable!(),
    }
}

fn main() {
    let lines: Vec<String> = stdin().lock().lines().map(|line| line.unwrap()).collect();
    let facts: Vec<_> = lines.into_iter().map(decode_fact).collect();

    let mut names: Vec<String> = vec![];

    let mut register_name = |name: &str| {
        if !names.iter().any(|a| a == name) {
            names.push(name.to_string());
        }
    };

    for fact in &facts {
        match fact {
            Fact::Loc(name, _) => {
                register_name(name);
            }

            Fact::Delta(name, _, other) => {
                register_name(name);
                register_name(other);
            }

            Fact::Betw(name, a, b) => {
                register_name(name);
                register_name(a);
                register_name(b);
            }
        }
    }

    let n = names.len();
    let id_of = |name: &str| names.iter().position(|a| *a == *name).unwrap();

    let mut a = DMatrix::<f64>::zeros(n, n);
    let mut bx = DVector::<f64>::zeros(n);
    let mut by = DVector::<f64>::zeros(n);
    let mut constrained: Vec<bool> = vec![false; n];

    for fact in facts {
        match fact {
            Fact::Loc(name, crd) => {
                let i = id_of(&name);
                let [x0, y0] = crd;
                assert!(!constrained[i]);

                a[(i, i)] = 1.0;
                bx[i] = x0 as f64;
                by[i] = y0 as f64;
                constrained[i] = true;
            }

            Fact::Delta(name, dcrd, other) => {
                let i = id_of(&name);
                let [dx, dy] = dcrd;
                let j = id_of(&other);

                a[(i, i)] = 1.0;
                a[(i, j)] = -1.0;
                bx[i] = dx as f64;
                by[i] = dy as f64;
                constrained[i] = true;

                if names[j] == "H" {
                    a[(j, j)] = 1.0;
                    a[(j, i)] = -1.0;
                    bx[j] = -dx as f64;
                    by[j] = -dy as f64;
                    constrained[j] = true;
                }
            }

            Fact::Betw(name, other1, other2) => {
                let i = id_of(&name);
                let j1 = id_of(&other1);
                let j2 = id_of(&other2);

                a[(i, i)] = 1.0;
                a[(i, j1)] = -0.5;
                a[(i, j2)] = -0.5;
                constrained[i] = true;
            }
        }
    }

    eprintln!("{names:?}\n{constrained:?}");

    let alu = a.lu();
    let x = alu.solve(&bx).expect("a is singular");
    let y = alu.solve(&by).expect("a is singular");
    let i = id_of("SHOVEL");
    println!("{},{}", x[i].round() as i32, y[i].round() as i32);
}
