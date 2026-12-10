use anyhow::{Result, bail};
use std::env::args;
use std::fs::read_to_string;

use aoc2026::{
    d1p1, d1p2, d2p1, d2p2, d3p1, d3p2, d4p1, d4p2, d4p2a, d5p1, d5p2, d6p1, d6p2, d7p1, d7p2,
    d8p1, d8p2, d9p1, d9p2, d10p1, d10p2,
};

fn main() -> Result<()> {
    let args: Vec<_> = args().collect();
    let [_, input_path, day, part] = &args[..] else {
        bail!("usage: aoc2026 <input path> <day> <part>")
    };

    let input = read_to_string(input_path)?;
    let answer = match (day.as_str(), part.as_str()) {
        ("1", "1") => d1p1::solve(&input).to_string(),
        ("1", "2") => d1p2::solve(&input).to_string(),
        ("2", "1") => d2p1::solve(&input).to_string(),
        ("2", "2") => d2p2::solve(&input).to_string(),
        ("3", "1") => d3p1::solve(&input).to_string(),
        ("3", "2") => d3p2::solve(&input).to_string(),
        ("4", "1") => d4p1::solve(&input).to_string(),
        ("4", "2") => d4p2::solve(&input).to_string(),
        ("4", "2a") => d4p2a::solve(&input).to_string(),
        ("5", "1") => d5p1::solve(&input).to_string(),
        ("5", "2") => d5p2::solve(&input).to_string(),
        ("6", "1") => d6p1::solve(&input).to_string(),
        ("6", "2") => d6p2::solve(&input).to_string(),
        ("7", "1") => d7p1::solve(&input).to_string(),
        ("7", "2") => d7p2::solve(&input).to_string(),
        ("8", "1") => d8p1::solve(&input).to_string(),
        ("8", "2") => d8p2::solve(&input).to_string(),
        ("9", "1") => d9p1::solve(&input).to_string(),
        ("9", "2") => d9p2::solve(&input).to_string(),
        ("10", "1") => d10p1::solve(&input).to_string(),
        ("10", "2") => d10p2::solve(&input).to_string(),
        _ => bail!("invalid day/part"),
    };

    println!("{answer}");
    Ok(())
}
