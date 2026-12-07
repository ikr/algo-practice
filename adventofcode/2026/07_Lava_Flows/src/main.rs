use std::io::{BufRead, stdin};
use z3::{SatResult, Solver, ast::Real};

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

    let id_of = |name: &str| names.iter().position(|a| *a == *name).unwrap();

    let vars: Vec<(Real, Real)> = names
        .iter()
        .map(|n| {
            (
                Real::new_const(format!("x_{n}")),
                Real::new_const(format!("y_{n}")),
            )
        })
        .collect();

    let num = |v: i32| Real::from_rational(v as i64, 1);
    let solver = Solver::new();

    for fact in facts {
        match fact {
            Fact::Loc(name, [x0, y0]) => {
                let (x, y) = &vars[id_of(&name)];
                solver.assert(x.eq(num(x0)));
                solver.assert(y.eq(num(y0)));
            }

            Fact::Delta(name, [dx, dy], other) => {
                let (x, y) = &vars[id_of(&name)];
                let (x1, y1) = &vars[id_of(&other)];
                solver.assert(x.eq(x1 + num(dx)));
                solver.assert(y.eq(y1 + num(dy)));
            }

            Fact::Betw(name, other1, other2) => {
                let (x, y) = &vars[id_of(&name)];
                let (x1, y1) = &vars[id_of(&other1)];
                let (x2, y2) = &vars[id_of(&other2)];
                solver.assert((x * num(2)).eq(x1 + x2));
                solver.assert((y * num(2)).eq(y1 + y2));
            }
        }
    }

    assert_eq!(solver.check(), SatResult::Sat);
    let model = solver.get_model().unwrap();

    let (xv, yv) = &vars[id_of("X")];
    let xr = model.eval(xv, true).unwrap();
    let yr = model.eval(yv, true).unwrap();
    let (xn, xd) = xr.as_rational().unwrap(); // (numerator, denominator)
    let (yn, yd) = yr.as_rational().unwrap();

    println!(
        "{},{}",
        (xn as f64 / xd as f64).round() as i32,
        (yn as f64 / yd as f64).round() as i32
    );
}
