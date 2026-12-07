use anyhow::Result;
use std::io::BufRead;

pub fn solve(reader: impl BufRead) -> Result<()> {
    let mut total = 0;
    for line in reader.lines() {
        let s = line?.into_bytes();
        let period = (1..=s.len())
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
        total += period;
    }

    println!("{total}");
    Ok(())
}
