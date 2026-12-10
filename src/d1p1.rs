use anyhow::Result;
use std::cmp::Reverse;
use std::io::{Read, read_to_string};

pub fn solve(reader: impl Read) -> Result<()> {
    let mut counts = [0u32; 1000];
    for line in read_to_string(reader)?.lines() {
        counts[line.parse::<usize>()?] += 1;
    }

    let mut values: Vec<usize> = (0..counts.len()).filter(|&v| counts[v] > 0).collect();
    values.sort_by_key(|&v| Reverse(counts[v]));
    let answer: usize = values[..3].iter().product();

    println!("{answer}");
    Ok(())
}
