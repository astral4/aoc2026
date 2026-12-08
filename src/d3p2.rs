use anyhow::Result;
use std::io::{Read, read_to_string};

pub fn solve(reader: impl Read) -> Result<()> {
    let input = read_to_string(reader)?;
    let lines: Vec<_> = input.lines().map(str::as_bytes).collect();

    let height = lines.len();
    let width = lines.iter().map(|line| line.len()).max().unwrap_or(0);

    // Time complexity is O(R^3 * C / 64), so we let the shorter side be the rows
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
    // Each square has a top corner in row r.
    // Going clockwise, the next corner is k rows down and e columns right; i.e. its bounding box has side k + e.
    for k in 0..rows {
        for e in 1..rows - k {
            for r in 0..rows - k - e {
                total += quad_count(row(r), row(r + e), row(r + k), row(r + k + e), k, e);
            }
        }
    }

    println!("{total}");
    Ok(())
}

/// Counts squares with corners top (r, x+k), left (r+e, x), right (r+k, x+k+e), and bottom (r+k+e, x+e),
/// given the bitset rows for those corners.
fn quad_count(top: &[u64], left: &[u64], right: &[u64], bottom: &[u64], k: usize, e: usize) -> u32 {
    // data words (no padding word)
    let words = top.len() - 1;
    // largest word shift used below
    let ws = (k + e) / 64;
    if ws >= words {
        return 0;
    }

    let overlap = words - ws;
    let top = shifted(top, k, overlap);
    let left = shifted(left, 0, overlap);
    let right = shifted(right, k + e, overlap);
    let bottom = shifted(bottom, e, overlap);

    let mut count = 0;
    for i in 0..overlap {
        count += (top(i) & left(i) & right(i) & bottom(i)).count_ones();
    }
    count
}

/// Word `i` of `row` shifted so that bit x holds bit x + `shift` of the row, for `i` in `0..n`.
fn shifted(row: &[u64], shift: usize, n: usize) -> impl Fn(usize) -> u64 {
    // word shift, bit shift
    let (ws, bs) = (shift / 64, shift % 64);
    let lo = &row[ws..ws + n];
    let hi = &row[ws + 1..ws + 1 + n];
    // Shifting left by 1 and then by 63 - bs gives 0 when bs == 0, where a single `<< 64` would overflow.
    move |i| (lo[i] >> bs) | ((hi[i] << 1) << (63 - bs))
}
