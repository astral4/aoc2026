use anyhow::{Result, anyhow, bail};
use std::io::{Read, read_to_string};

pub fn solve(reader: impl Read) -> Result<()> {
    let input = read_to_string(reader)?;
    let mut lines = input.lines();

    let seed = field(lines.next(), "Seed")?.as_bytes();
    let start = field(lines.next(), "Password start")?.parse::<u64>()? + 100_000_000_000_000;
    let len: u64 = field(lines.next(), "Password length")?.parse()?;

    if seed.len() < 2 {
        bail!("seed must have at least 2 letters")
    }

    let password: String = (start - 1..start - 1 + len)
        .map(|p| char_at(seed, p) as char)
        .collect();

    println!("{password}");
    Ok(())
}

/// Returns the `value` part of a line of the form `{label}: {value}`.
fn field<'a>(line: Option<&'a str>, label: &str) -> Result<&'a str> {
    line.and_then(|line| line.strip_prefix(label)?.strip_prefix(": "))
        .ok_or_else(|| anyhow!("expected a line of the form `{label}: <value>`"))
}

/// Returns the character at index `i` of the fully extended string.
#[expect(clippy::cast_possible_truncation)]
fn char_at(seed: &[u8], mut i: u64) -> u8 {
    // After step N, the string has length s + N(N + 1)/2. Step N appends the reverse of indices [N - 1, 2N - 2],
    // so the j-th appended character (j = 0..N) equals the character at index 2N - 2 - j.
    let len = seed.len() as u64;
    while i >= len {
        let q = u128::from(i - len);
        // Largest k with k(k + 1)/2 <= q. The position falls in step N = k + 1.
        let k = (((8 * q + 1).isqrt() - 1) / 2) as u64;
        // Offset within step N's appended block
        let j = i - len - k * (k + 1) / 2;
        i = 2 * k - j; // = 2N - 2 - j
    }

    seed[i as usize]
}
