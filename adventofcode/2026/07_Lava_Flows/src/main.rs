use std::io::{BufRead, stdin};

type Crd = [i32; 2];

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
    let name = words[0].to_string();

    match [words[1], words[2]] {
        ["is", "at"] => Fact::Loc(name, decode_crd(words[3])),
        ["is", "between"] => Fact::Betw(name, words[3].to_string(), words[5].to_string()),
        ["is", _] => Fact::Delta(name, decode_crd(words[2]), words[4].to_string()),
        _ => unreachable!(),
    }
}

fn add(a: Crd, b: Crd) -> Crd {
    let [ax, ay] = a;
    let [bx, by] = b;
    [ax + bx, ay + by]
}

fn between(a: Crd, b: Crd) -> Crd {
    let [ax, ay] = a;
    let [bx, by] = b;
    [(ax + bx) / 2, (ay + by) / 2]
}

struct Dfs {
    names: Vec<String>,
    locs: Vec<Option<Crd>>,
    graph: Vec<Vec<usize>>,
    deltas: Vec<Option<Crd>>,
}

impl Dfs {
    fn id_of(&self, name: &str) -> usize {
        self.names.iter().position(|a| *a == *name).unwrap()
    }

    fn discover(&mut self, id: usize) -> Crd {
        if let Some(crd) = self.locs[id] {
            crd
        } else {
            match self.graph[id][..] {
                [v] => add(self.discover(v), self.deltas[id].unwrap()),
                [v1, v2] => between(self.discover(v1), self.discover(v2)),
                _ => unreachable!("name:{} id:{id} edges:{:?}", self.names[id], self.graph[id]),
            }
        }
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

    let mut locs: Vec<Option<Crd>> = vec![None; n];
    let mut deltas: Vec<Option<Crd>> = vec![None; n];
    let mut graph: Vec<Vec<usize>> = vec![vec![]; n];

    for fact in facts {
        match fact {
            Fact::Loc(name, crd) => {
                locs[id_of(&name)] = Some(crd);
            }

            Fact::Delta(name, dcrd, other) => {
                let u = id_of(&name);
                let v = id_of(&other);
                graph[u].push(v);
                deltas[u] = Some(dcrd);
            }

            Fact::Betw(name, a, b) => {
                let u = id_of(&name);
                let v1 = id_of(&a);
                let v2 = id_of(&b);
                graph[u].extend([v1, v2]);
            }
        }
    }

    let mut dfs = Dfs {
        names,
        locs,
        deltas,
        graph,
    };

    let [x0, y0] = dfs.discover(dfs.id_of("SHOVEL"));
    eprintln!("Shovel: {x0},{y0}");

    let unknowns = [
        "RWFWJK", "GQ", "MJDR", "DT", "MSDBRQ", "FRFRMR", "SCB", "GJBC", "GG", "JH", "BR", "RKKWV",
        "JMKMF", "GHQGS", "DKGCQT", "NGMBQ", "BFFPW", "SPNVSG", "QM", "FVCV", "CK", "CQRRPN",
        "MPMCRC", "HSC", "TQRJ", "CMQBCJ",
    ];
    for name in unknowns {
        let id = dfs.id_of(name);
        dfs.locs[id] = Some([0, 0]);
    }

    for u in 0..n {
        dfs.discover(u);
    }

    let mut locs: Vec<Crd> = dfs.locs.iter().filter_map(|mb_crd| *mb_crd).collect();
    locs.sort();
    eprintln!("{locs:?}");
    let [x, y] = locs[locs.len() / 2];
    println!("{x},{y}");
}
