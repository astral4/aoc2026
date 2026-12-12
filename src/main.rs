use anyhow::{Result, bail};
use std::env::args;
use std::fs::read_to_string;

fn main() -> Result<()> {
    let args: Vec<_> = args().collect();
    let [_, input_path, day, part] = &args[..] else {
        bail!("usage: aoc2026 <input path> <day> <part>")
    };

    let input = read_to_string(input_path)?;

    macro_rules! dispatch {
        ($($module:ident)*) => {
            match format!("d{day}p{part}").as_str() {
                $(stringify!($module) => ::aoc2026::$module::solve(&input).to_string(),)*
                _ => bail!("invalid day/part"),
            }
        };
    }
    let answer = dispatch!(
        d1p1 d1p2 d2p1 d2p2 d3p1 d3p2 d4p1 d4p2 d4p2a d5p1 d5p2 d6p1 d6p2 d7p1 d7p2 d8p1 d8p2 d9p1 d9p2 d10p1 d10p2 d11p1 d11p2 d12p1 d12p1a
    );

    println!("{answer}");
    Ok(())
}
