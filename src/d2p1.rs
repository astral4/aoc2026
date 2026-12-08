use anyhow::{Result, anyhow, bail};
use std::io::{Read, read_to_string};

pub fn solve(reader: impl Read) -> Result<()> {
    let mut current = 0;
    let mut total = 0;
    for b in read_to_string(reader)?
        .lines()
        .next()
        .ok_or_else(|| anyhow!("empty input"))?
        .bytes()
    {
        let Some(t) = color_index(b) else {
            bail!("invalid color")
        };
        total += usize::from((t + 5 - current) % 6 + 1);
        current = t;
    }
    println!("{total}");
    Ok(())
}

fn color_index(b: u8) -> Option<u8> {
    match b {
        b'r' => Some(0),
        b'o' => Some(1),
        b'y' => Some(2),
        b'g' => Some(3),
        b'b' => Some(4),
        b'v' => Some(5),
        _ => None,
    }
}
