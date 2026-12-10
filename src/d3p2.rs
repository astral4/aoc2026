use anyhow::Result;
use std::io::{Read, read_to_string};
use std::iter::zip;

pub fn solve(reader: impl Read) -> Result<()> {
    let input = read_to_string(reader)?;
    let lines: Vec<_> = input.lines().map(str::as_bytes).collect();

    let height = lines.len();
    let width = lines[0].len();

    // Time complexity is O(R^3 * C / 64), so we let the shorter side be the rows.
    let transpose = height > width;
    let (rows, cols) = if transpose {
        (width, height)
    } else {
        (height, width)
    };

    let words = cols.div_ceil(64);
    let plane = rows * words;
    // shifted[s * plane + w * rows + r] = word w of row r, shifted so that bit x holds bit x + s of the row.
    // Each plane is stored one word column at a time, so we can skip the columns that cannot contribute.
    // Only shifts below `rows` are needed. Plane 0 is the grid itself.
    let mut shifted = vec![0u64; rows * plane];
    for (r, line) in lines.iter().enumerate() {
        for (c, &ch) in line.iter().enumerate() {
            if ch == b'#' {
                let (i, j) = if transpose { (c, r) } else { (r, c) };
                shifted[j / 64 * rows + i] |= 1 << (j % 64);
            }
        }
    }
    for s in 1..rows {
        let (prev, current) = shifted[(s - 1) * plane..(s + 1) * plane].split_at_mut(plane);
        // Word w + 1 of a row is `rows` entries after word w, so we can shift the entire plane in one pass.
        let (body, last) = current.split_at_mut(plane - rows);
        for ((dst, &lo), &hi) in zip(body, &*prev).zip(&prev[rows..]) {
            *dst = (lo >> 1) | (hi << 63);
        }
        for (dst, &lo) in zip(last, &prev[plane - rows..]) {
            *dst = lo >> 1;
        }
    }

    // `n` consecutive rows of word column `w` starting at row `r`, shifted by `s`.
    let rows_at = |s, w, r, n| &shifted[s * plane + w * rows + r..][..n];

    let mut total = 0;
    // Each square has a top corner in row r.
    // Going clockwise, the next corner is k rows down and e columns right; i.e. its bounding box has side k + e.
    for k in 0..rows {
        for e in 1..rows - k {
            let n = rows - k - e;
            // `right` is shifted by k + e, so it's 0 when x >= cols - (k + e), and later word columns cannot contribute.
            for w in 0..(cols - k - e).div_ceil(64) {
                let top = rows_at(k, w, 0, n);
                let left = rows_at(0, w, e, n);
                let right = rows_at(k + e, w, k, n);
                let bottom = rows_at(e, w, k + e, n);
                total += zip(top, left)
                    .zip(right)
                    .zip(bottom)
                    .map(|(((t, l), r), b)| (t & l & r & b).count_ones())
                    .sum::<u32>();
            }
        }
    }

    println!("{total}");
    Ok(())
}
