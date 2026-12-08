use anyhow::Result;
use std::io::{Read, read_to_string};

pub fn solve(reader: impl Read) -> Result<()> {
    let mut s = read_to_string(reader)?.into_bytes();
    s.retain(|&b| b != b'\n' && b != b'\r');

    let answer = (1..=s.len())
        .find(|&p| {
            (0..p).all(|i| {
                let mut seen = None;
                s[i..]
                    .iter()
                    .step_by(p)
                    .all(|&c| c == b'?' || *seen.get_or_insert(c) == c)
            })
        })
        .unwrap_or(0);

    println!("{answer}");
    Ok(())
}
