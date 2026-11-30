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
    let (top_level, _) = *lps.last().unwrap();

    if top_level >= lps.len() {
        return INF;
    }

    if top_level == 0 {
        return lps.last().unwrap().1;
    }

    let indices_by_level: Vec<Vec<usize>> = lps
        .iter()
        .enumerate()
        .filter(|(_, (l, _))| *l <= top_level)
        .fold(vec![vec![]; top_level + 1], |mut agg, (i, &(l, _))| {
            if l <= top_level {
                agg[l].push(i);
            }

            agg
        });

    // DP state S(i, j) -- stamina to attain level i, having the very last monster defeated
    // at index j

    let mut state: Vec<u64> = vec![INF; lps.len()];

    for &j in &indices_by_level[0] {
        state[j] = lps[j].1;
    }

    #[allow(clippy::needless_range_loop)]
    for j in 1..top_level {
        let mut new_state = vec![INF; lps.len()];
        let lo = prefix_min(&state);

        for jj in 0..=j {
            for &k in &indices_by_level[jj] {
                if k != 0 && lo[k - 1] < INF {
                    new_state[k] = new_state[k].min(lo[k - 1] + lps[k].1);
                }
            }
        }

        state = new_state;
    }

    state.into_iter().min().unwrap() + lps.last().unwrap().1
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
