use proconio::input;
use std::io::{BufWriter, Write, stdout};

fn main() {
    let stdout = stdout();
    let handle = stdout.lock();
    let mut writer = BufWriter::new(handle);

    input! {
        n: usize,
        k: usize,
        s: String,
    }

    assert_eq!(s.len(), n);

    let on_indices: Vec<usize> = s
        .chars()
        .enumerate()
        .filter_map(|(i, c)| (c == 'o').then_some(i))
        .collect();

    let mut result: usize = 0;
    let mut covered: Vec<bool> = vec![false; n];

    for p in on_indices {
        if !covered[p.saturating_sub(k)] {
            result += 1;
        }

        covered[p] = true;
    }

    writeln!(writer, "{result}").unwrap();
    writer.flush().unwrap();
}
