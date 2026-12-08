use anyhow::Result;
use std::io::{Read, read_to_string};

pub fn solve(reader: impl Read) -> Result<()> {
    let input = read_to_string(reader)?;
    let lines: Vec<_> = input.lines().map(str::as_bytes).collect();

    let height = lines.len();
    let width = lines.iter().map(|line| line.len()).max().unwrap_or(0);

    // Time complexity is O(R^2 * C / 64), so we let the shorter side be the rows
    let transpose = height > width;
    let (rows, cols) = if transpose {
        (width, height)
    } else {
        (height, width)
    };

    let words = cols.div_ceil(64) + 1; // +1 zero padding word per row
    let mut bits = vec![0; rows * words];
    for (r, line) in lines.iter().enumerate() {
        for (c, &ch) in line.iter().enumerate() {
            if ch == b'#' {
                let (i, j) = if transpose { (c, r) } else { (r, c) };
                bits[i * words + j / 64] |= 1 << (j % 64);
            }
        }
    }

    let row = |i| &bits[i * words..(i + 1) * words];
    let mut total = 0;
    for r in 0..rows {
        for d in 1..rows - r {
            total += pair_count(row(r), row(r + d), d);
        }
    }

    println!("{total}");
    Ok(())
}

/// Counts squares formed by two bitset rows that are `d` apart.
fn pair_count(a: &[u64], b: &[u64], d: usize) -> u32 {
    // data words (no padding word)
    let words = a.len() - 1;
    // word shift, bit shift
    let (ws, bs) = (d / 64, d % 64);
    if ws >= words {
        return 0;
    }

    let overlap = words - ws;
    let (a0, b0) = (&a[..overlap], &b[..overlap]);
    let (a1, b1) = (&a[ws..ws + overlap], &b[ws..ws + overlap]);
    let (a2, b2) = (&a[ws + 1..ws + 1 + overlap], &b[ws + 1..ws + 1 + overlap]);

    let mut count = 0;
    for i in 0..overlap {
        let both = a0[i] & b0[i];
        // Bit c of `shifted` is bit c + d of (a & b).
        // Shifting left by 1 and then by 63 - bs gives 0 when bs == 0, where a single `<< 64` would overflow.
        let shifted = ((a1[i] & b1[i]) >> bs) | (((a2[i] & b2[i]) << 1) << (63 - bs));
        count += (both & shifted).count_ones();
    }
    count
}
