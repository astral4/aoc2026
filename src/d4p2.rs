use anyhow::Result;
use std::io::BufRead;

pub fn solve(reader: impl BufRead) -> Result<()> {
    let mut s = Vec::new();
    for line in reader.lines() {
        s.append(&mut line?.into_bytes());
    }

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
