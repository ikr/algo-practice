use proconio::{input, marker::Usize1};
use std::io::{BufWriter, Write, stdout};

const INF: u64 = 1_000_000_000_000_000;

fn min_total_stamina_to_defeat_final_monster(lps: Vec<(usize, u64)>) -> Option<u64> {
    let n = lps.len();

    let indices_by_level: Vec<Vec<usize>> =
        lps.iter()
            .enumerate()
            .fold(vec![vec![]; n], |mut agg, (i, &(l, _))| {
                if l < n {
                    agg[l].push(i);
                }

                agg
            });

    // DP state S(i, j) -- stamina to attain level i, having the very last monster defeated
    // at index j

    let mut state: Vec<u64> = vec![];

    for &j in &indices_by_level[0] {
        state[j] = lps[j].1;
    }

    todo!()
}

fn main() {
    let stdout = stdout();
    let handle = stdout.lock();
    let mut writer = BufWriter::new(handle);

    input! {
        n: usize,
        lps: [(Usize1, u64); n],
    }

    let result = min_total_stamina_to_defeat_final_monster(lps)
        .map(|x| x.to_string())
        .unwrap_or("-1".to_string());

    writeln!(writer, "{result}").unwrap();
    writer.flush().unwrap();
}
