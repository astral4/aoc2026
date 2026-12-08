use anyhow::{Result, anyhow, bail};
use std::io::{Read, read_to_string};

pub fn solve(reader: impl Read) -> Result<()> {
    let mut n = 0;
    let mut min_non_red = u8::MAX;

    for b in read_to_string(reader)?
        .lines()
        .next()
        .ok_or_else(|| anyhow!("empty input"))?
        .bytes()
    {
        let Some(t) = color_index(b) else {
            bail!("invalid color")
        };
        n += 1;
        if t != 0 && t < min_non_red {
            min_non_red = t;
        }
    }

    let answer = if min_non_red == u8::MAX {
        // empty or all red
        6 * n
    } else {
        6 * (n - 1) + usize::from(min_non_red)
    };

    println!("{answer}");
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
