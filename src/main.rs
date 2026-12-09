use anyhow::{Result, anyhow, bail};
use std::env::args_os;
use std::fs::File;

use aoc2026::{
    d1p1, d1p2, d2p1, d2p2, d3p1, d3p2, d4p1, d4p2, d4p2a, d5p1, d5p2, d6p1, d6p2, d7p1, d7p2,
    d8p1, d8p2, d9p1, d9p2,
};

fn main() -> Result<()> {
    let mut args = args_os().skip(1);

    let Some(input_path) = args.next() else {
        bail!("input path required")
    };
    let day = args
        .next()
        .ok_or_else(|| anyhow!("day required"))?
        .into_string()
        .map_err(|_| anyhow!("day value is invalid UTF-8"))?;
    let part = args
        .next()
        .ok_or_else(|| anyhow!("part required"))?
        .into_string()
        .map_err(|_| anyhow!("part value is invalid UTF-8"))?;

    let mut reader = File::open(input_path)?;

    match (day.as_str(), part.as_str()) {
        ("1", "1") => d1p1::solve(&mut reader),
        ("1", "2") => d1p2::solve(&mut reader),
        ("2", "1") => d2p1::solve(&mut reader),
        ("2", "2") => d2p2::solve(&mut reader),
        ("3", "1") => d3p1::solve(&mut reader),
        ("3", "2") => d3p2::solve(&mut reader),
        ("4", "1") => d4p1::solve(&mut reader),
        ("4", "2") => d4p2::solve(&mut reader),
        ("4", "2a") => d4p2a::solve(&mut reader),
        ("5", "1") => d5p1::solve(&mut reader),
        ("5", "2") => d5p2::solve(&mut reader),
        ("6", "1") => d6p1::solve(&mut reader),
        ("6", "2") => d6p2::solve(&mut reader),
        ("7", "1") => d7p1::solve(&mut reader),
        ("7", "2") => d7p2::solve(&mut reader),
        ("8", "1") => d8p1::solve(&mut reader),
        ("8", "2") => d8p2::solve(&mut reader),
        ("9", "1") => d9p1::solve(&mut reader),
        ("9", "2") => d9p2::solve(&mut reader),
        _ => bail!("invalid day/part"),
    }
}
