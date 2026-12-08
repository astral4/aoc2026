use anyhow::Result;
use std::io::{Read, read_to_string};
use std::iter::zip;

pub fn solve(reader: impl Read) -> Result<()> {
    let input = read_to_string(reader)?;
    let lines: Vec<_> = input.lines().map(str::as_bytes).collect();

    let height = lines.len();
    let width = lines.iter().map(|line| line.len()).max().unwrap_or(0);

    // Time complexity is O(R^2 * (R + C) / 64), so we let the shorter side be the rows.
    let transpose = height > width;
    let (rows, cols) = if transpose {
        (width, height)
    } else {
        (height, width)
    };

    // The rows are stored back to back as one long bitset. Each row has room for `cols + rows` bits, so shifting the whole bitset
    // by d < rows only moves bits of the next row into positions >= cols, where they never line up with a set bit of an unshifted row.
    // We have an extra row at the end to keep all shifted reads in bounds.
    let stride = (cols + rows).div_ceil(64);
    let mut bits = vec![0; (rows + 1) * stride];
    for (r, line) in lines.iter().enumerate() {
        for (c, &ch) in line.iter().enumerate() {
            if ch == b'#' {
                let (i, j) = if transpose { (c, r) } else { (r, c) };
                bits[i * stride + j / 64] |= 1 << (j % 64);
            }
        }
    }

    let mut total = 0;
    for d in 1..rows {
        // Count squares with side d and top-left corner in row r for all r at once.
        let n = (rows - d) * stride;
        let top = &bits[..];
        let bottom = &bits[d * stride..];
        total += zip(&top[..n], &bottom[..n])
            .zip(shifted(top, d, n))
            .zip(shifted(bottom, d, n))
            .map(|(((&i, &j), k), l)| (i & j & k & l).count_ones())
            .sum::<u32>();
    }

    println!("{total}");
    Ok(())
}

/// The first `n` words of `bits` shifted so that bit x holds bit x + `shift`.
fn shifted(bits: &[u64], shift: usize, n: usize) -> impl Iterator<Item = u64> {
    let (ws, bs) = (shift / 64, shift % 64);
    // Shifting left by 1 and then by 63 - bs gives 0 when bs == 0, where a single `<< 64` would overflow.
    zip(&bits[ws..ws + n], &bits[ws + 1..ws + 1 + n])
        .map(move |(&lo, &hi)| (lo >> bs) | ((hi << 1) << (63 - bs)))
}
