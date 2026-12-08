use anyhow::{Context, Result, anyhow};
use std::io::{Read, read_to_string};
use tap::Pipe;

const LO: usize = 100;
const N: usize = 900; // 100..=999

pub fn solve(reader: impl Read) -> Result<()> {
    let mut counts = [0u32; N];
    for line in read_to_string(reader)?.lines() {
        let num: usize = line.parse().context("invalid number")?;
        counts[num.wrapping_sub(LO)] += 1;
    }

    let answer = counts
        .iter()
        .enumerate()
        .map(|(i, &c)| (i + LO, c))
        .pipe(bottom3_product)
        .ok_or_else(|| anyhow!("less than 3 distinct values"))?;

    println!("{answer}");
    Ok(())
}

fn bottom3_product(iter: impl Iterator<Item = (usize, u32)>) -> Option<usize> {
    // (count, value)
    let mut bottom = [(u32::MAX, 0); 3];
    for (v, c) in iter {
        if c == 0 {
            continue;
        }
        if c < bottom[2].0 {
            if c < bottom[0].0 {
                bottom = [(c, v), bottom[0], bottom[1]];
            } else if c < bottom[1].0 {
                bottom = [bottom[0], (c, v), bottom[1]];
            } else {
                bottom[2] = (c, v);
            }
        }
    }
    if bottom[2].0 == u32::MAX {
        None
    } else {
        Some(bottom[0].1 * bottom[1].1 * bottom[2].1)
    }
}
