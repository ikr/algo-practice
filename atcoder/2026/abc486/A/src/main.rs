use itertools::Itertools;
use proconio::input;
use std::io::{BufWriter, Write, stdout};

fn main() {
    let stdout = stdout();
    let handle = stdout.lock();
    let mut writer = BufWriter::new(handle);

    input! {
        n: usize,
        s: String,
    }

    assert_eq!(s.len(), n);

    let result = s
        .chars()
        .map(|c| {
            match c {
                'A' => "Alpha",
                'B' => "Bravo",
                'C' => "Charlie",
                _ => unreachable!(),
            }
            .to_string()
        })
        .join(" ");

    writeln!(writer, "{result}").unwrap();
    writer.flush().unwrap();
}
