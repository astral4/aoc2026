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
        .pipe(top3_product)
        .ok_or_else(|| anyhow!("less than 3 distinct values"))?;

    println!("{answer}");
    Ok(())
}

fn top3_product<I: Iterator<Item = (usize, u32)>>(iter: I) -> Option<usize> {
    // (count, value)
    let mut top = [(0, 0); 3];
    for (v, c) in iter {
        if c > top[2].0 {
            if c > top[0].0 {
                top = [(c, v), top[0], top[1]];
            } else if c > top[1].0 {
                top = [top[0], (c, v), top[1]];
            } else {
                top[2] = (c, v);
            }
        }
    }
    if top[2].0 == 0 {
        None
    } else {
        // 999^3 < 2^32, so u32 is enough
        Some(top[0].1 * top[1].1 * top[2].1)
    }
}
