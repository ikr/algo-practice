use itertools::Itertools;
use proconio::input;
use std::io::{BufWriter, Write, stdout};

fn main() {
    let stdout = stdout();
    let handle = stdout.lock();
    let mut writer = BufWriter::new(handle);

    input! {
        n: usize,
        m: usize,
        mut aa: [u8; n],
        xys: [(u8, u8); m],
    }

    for (x, y) in xys {
        let i = aa.iter().position(|&a| a == x).unwrap();
        aa[i] = y;
    }

    aa.sort();
    let result = aa.into_iter().join(" ");
    writeln!(writer, "{result}").unwrap();
    writer.flush().unwrap();
}
