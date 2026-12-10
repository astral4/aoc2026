use anyhow::Result;
use std::io::{Read, read_to_string};
use std::iter::zip;

pub fn solve(reader: impl Read) -> Result<()> {
    let input = read_to_string(reader)?;
    let lines: Vec<_> = input.lines().map(str::as_bytes).collect();

    let height = lines.len();
    let width = lines[0].len();

    // Time complexity is O(R^2 * C / 64), so we let the shorter side be the rows.
    let transpose = height > width;
    let (rows, cols) = if transpose {
        (width, height)
    } else {
        (height, width)
    };

    // The grid is stored one column of 64-bit words at a time: bits[w * rows + r] = word w of row r.
    // This keeps each word column contiguous, so we can skip the columns that cannot contribute.
    // An extra all-zero word column keeps shifted reads in bounds.
    let words = cols.div_ceil(64) + 1;
    let mut bits = vec![0u64; words * rows];
    for (r, line) in lines.iter().enumerate() {
        for (c, &ch) in line.iter().enumerate() {
            if ch == b'#' {
                let (i, j) = if transpose { (c, r) } else { (r, c) };
                bits[j / 64 * rows + i] |= 1 << (j % 64);
            }
        }
    }

    // `n` consecutive rows of word column `w` starting at row `r`.
    let col = |w, r, n| &bits[w * rows + r..][..n];

    let mut total = 0;
    for d in 1..rows {
        // Count squares with side d and top-left corner in row r for all r at once.
        let n = rows - d;
        let (ws, bs) = (d / 64, d % 64);
        // A square with side d has its left edge at x < cols - d, so later word columns cannot contribute.
        for w in 0..(cols - d).div_ceil(64) {
            // Word column `w` shifted so that bit x holds bit x + d.
            // Shifting left by 1 and then by 63 - bs gives 0 when bs == 0, where a single `<< 64` would overflow.
            let shifted = |r| {
                zip(col(w + ws, r, n), col(w + ws + 1, r, n))
                    .map(move |(&lo, &hi)| (lo >> bs) | ((hi << 1) << (63 - bs)))
            };
            total += zip(col(w, 0, n), col(w, d, n))
                .zip(shifted(0))
                .zip(shifted(d))
                .map(|(((&i, &j), k), l)| (i & j & k & l).count_ones())
                .sum::<u32>();
        }
    }

    println!("{total}");
    Ok(())
}
