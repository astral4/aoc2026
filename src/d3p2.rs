use anyhow::Result;
use std::io::{Read, read_to_string};
use std::iter::zip;

pub fn solve(reader: impl Read) -> Result<()> {
    let input = read_to_string(reader)?;
    let lines: Vec<_> = input.lines().map(str::as_bytes).collect();

    let height = lines.len();
    let width = lines.iter().map(|line| line.len()).max().unwrap_or(0);

    // Time complexity is O(R^3 * C / 64), so we let the shorter side be the rows.
    let transpose = height > width;
    let (rows, cols) = if transpose {
        (width, height)
    } else {
        (height, width)
    };

    let words = cols.div_ceil(64);
    let plane = rows * words;
    // shifted[s * plane + r * words + i] = word i of row r, shifted so that bit x holds bit x + s of the row.
    // Only shifts below `rows` are needed. Plane 0 is the grid itself.
    let mut shifted = vec![0; rows * plane];
    for (r, line) in lines.iter().enumerate() {
        for (c, &ch) in line.iter().enumerate() {
            if ch == b'#' {
                let (i, j) = if transpose { (c, r) } else { (r, c) };
                shifted[i * words + j / 64] |= 1 << (j % 64);
            }
        }
    }
    for s in 1..rows {
        let (prev, current) = shifted[(s - 1) * plane..(s + 1) * plane].split_at_mut(plane);
        for (src, dst) in zip(prev.chunks_exact(words), current.chunks_exact_mut(words)) {
            shift_right_1(src, dst);
        }
    }

    // `n` consecutive rows starting at row `r`, shifted by `s`.
    let rows_at = |s, r, n| &shifted[s * plane + r * words..][..n * words];
    let mut total = 0;
    // Each square has a top corner in row r.
    // Going clockwise, the next corner is k rows down and e columns right; i.e. its bounding box has side k + e.
    for k in 0..rows {
        for e in 1..rows - k {
            let n = rows - k - e;
            let top = rows_at(k, 0, n);
            let left = rows_at(0, e, n);
            let right = rows_at(k + e, k, n);
            let bottom = rows_at(e, k + e, n);
            total += zip(top, left)
                .zip(right)
                .zip(bottom)
                .map(|(((t, l), r), b)| (t & l & r & b).count_ones())
                .sum::<u32>();
        }
    }

    println!("{total}");
    Ok(())
}

/// Sets `dst` to the bitset row `src` shifted so that bit x holds bit x + 1.
fn shift_right_1(src: &[u64], dst: &mut [u64]) {
    for (i, d) in dst.iter_mut().enumerate() {
        let hi = src.get(i + 1).copied().unwrap_or(0);
        *d = (src[i] >> 1) | (hi << 63);
    }
}
