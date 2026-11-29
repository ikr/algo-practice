use proconio::{input, marker::Usize1};
use std::io::{BufWriter, Write, stdout};

const INF: u64 = 1_000_000_000_000_000;

fn prefix_min(xs: &[u64]) -> Vec<u64> {
    xs.iter()
        .scan(u64::MAX, |state, &x| {
            *state = (*state).min(x);
            Some(*state)
        })
        .collect()
}

fn min_total_stamina_to_defeat_final_monster(lps: Vec<(usize, u64)>) -> u64 {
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

    let mut state: Vec<u64> = vec![INF; n];

    for &j in &indices_by_level[0] {
        state[j] = lps[j].1;
    }

    for j in 1..n {
        let mut new_state = vec![INF; n];
        let p = indices_by_level[j].partition_point(|&k| k < j);
        let lo = prefix_min(&state);

        if p < n {
            for k in p..indices_by_level[j].len() {
                if k != 0 && lo[k - 1] < INF {
                    new_state[k] = lo[k - 1] + lps[k].1;
                }
            }
        }

        state = new_state;
    }

    state.into_iter().min().unwrap()
}

fn main() {
    let stdout = stdout();
    let handle = stdout.lock();
    let mut writer = BufWriter::new(handle);

    input! {
        n: usize,
        lps: [(Usize1, u64); n],
    }

    let result = min_total_stamina_to_defeat_final_monster(lps);

    let output = if result < INF {
        result.to_string()
    } else {
        "-1".to_string()
    };

    writeln!(writer, "{output}").unwrap();
    writer.flush().unwrap();
}
