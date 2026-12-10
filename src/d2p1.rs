use anyhow::Result;
use std::io::{Read, read_to_string};

pub fn solve(reader: impl Read) -> Result<()> {
    let mut current = 0;
    let mut total = 0;
    for b in read_to_string(reader)?.trim_end().bytes() {
        let t = color_index(b);
        total += usize::from((t + 5 - current) % 6 + 1);
        current = t;
    }
    println!("{total}");
    Ok(())
}

fn color_index(b: u8) -> u8 {
    match b {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => unreachable!("invalid color"),
    }
}
