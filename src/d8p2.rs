use std::fmt::Display;

pub fn solve(input: &str) -> impl Display {
    let mut values = input.lines().map(|line| line.split_once(": ").unwrap().1);

    let seed = values.next().unwrap().as_bytes();
    let start = values.next().unwrap().parse::<u64>().unwrap() + 100_000_000_000_000;
    let len: u64 = values.next().unwrap().parse().unwrap();

    (start - 1..start - 1 + len)
        .map(|p| char_at(seed, p) as char)
        .collect::<String>()
}

/// Returns the character at index `i` of the fully extended string.
#[expect(clippy::cast_possible_truncation)]
fn char_at(seed: &[u8], mut i: u64) -> u8 {
    // After step N, the string has length s + N(N + 1)/2. Step N appends the reverse of indices [N - 1, 2N - 2],
    // so the j-th appended character (j = 0..N) equals the character at index 2N - 2 - j.
    let len = seed.len() as u64;
    while i >= len {
        let q = i - len;
        // Largest k with k(k + 1)/2 <= q. The position falls in step N = k + 1.
        let k = ((8 * q + 1).isqrt() - 1) / 2;
        // Offset within step N's appended block
        let j = q - k * (k + 1) / 2;
        i = 2 * k - j; // = 2N - 2 - j
    }

    seed[i as usize]
}
