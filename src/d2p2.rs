use anyhow::Result;
use std::io::{Read, read_to_string};

pub fn solve(reader: impl Read) -> Result<()> {
    let input = read_to_string(reader)?;
    let line = input.trim_end();

    let min = line.bytes().map(steps_from_red).min().unwrap();
    let answer = 6 * (line.len() - 1) + usize::from(min);

    println!("{answer}");
    Ok(())
}

fn steps_from_red(b: u8) -> u8 {
    match b {
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        b'r' => 6,
        _ => unreachable!("invalid color"),
    }
}
