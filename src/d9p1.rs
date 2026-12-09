use anyhow::Result;
use std::io::{Read, read_to_string};

const U: u8 = 1;
const R: u8 = 2;
const D: u8 = 4;
const L: u8 = 8;
const ALL: u8 = 15;
const DIRS: [u8; 4] = [U, R, D, L];

/// Base print times indexed by the cell's 4-bit open-edge mask.
const COST: [usize; 16] = {
    let mut t = [0; 16];
    t[(U | D) as usize] = 2; // |
    t[(L | R) as usize] = 3; // -
    t[(D | R) as usize] = 5; // F
    t[(D | L) as usize] = 7; // 7
    t[(U | R) as usize] = 11; // L
    t[(U | L) as usize] = 13; // J
    t
};

pub fn solve(reader: impl Read) -> Result<()> {
    let input = read_to_string(reader)?;

    let mut b = Board::parse(&input);
    b.deduce();
    let answer = b.printing_time();

    println!("{answer}");
    Ok(())
}

struct Board {
    /// Unpadded width.
    w: usize,
    /// Unpadded height
    h: usize,
    /// Padded width (w + 2).
    pw: usize,
    // Padded; false for '#' and the sentinel border.
    trace: Vec<bool>,
    // Per-cell mask of edges known to be open.
    open: Vec<u8>,
    // Per-cell mask of edges known to be closed.
    closed: Vec<u8>,
}

impl Board {
    fn parse(input: &str) -> Self {
        let rows: Vec<_> = input.lines().map(str::as_bytes).collect();
        let h = rows.len();
        let w = rows.iter().map(|r| r.len()).max().unwrap_or(0);
        let pw = w + 2;
        let n = pw * (h + 2);

        let mut trace = vec![false; n];
        let mut open = vec![0; n];
        let mut closed = vec![0; n];
        for (r, row) in rows.iter().enumerate() {
            for (c, &b) in row.iter().enumerate() {
                let i = (r + 1) * pw + (c + 1);
                trace[i] = b != b'#';
                if let Some(m) = shape_mask(b) {
                    open[i] = m;
                    closed[i] = ALL ^ m;
                }
            }
        }

        Self {
            w,
            h,
            pw,
            trace,
            open,
            closed,
        }
    }

    fn neighbor(&self, i: usize, d: u8) -> usize {
        match d {
            U => i - self.pw,
            R => i + 1,
            D => i + self.pw,
            _ => i - 1, // L
        }
    }

    /// Record edge `d` of cell `i` as open or closed. Also queues `i` if it is new.
    fn learn(&mut self, i: usize, d: u8, is_open: bool, stack: &mut Vec<usize>) {
        let mask = if is_open {
            &mut self.open[i]
        } else {
            &mut self.closed[i]
        };
        if *mask & d == 0 {
            *mask |= d;
            stack.push(i);
        }
    }

    /// Run the local rules until a fixed point is reached.
    fn deduce(&mut self) {
        let n = self.trace.len();
        let mut stack: Vec<_> = Vec::with_capacity(n);

        for i in 0..n {
            if !self.trace[i] {
                continue;
            }
            for d in DIRS {
                if !self.trace[self.neighbor(i, d)] {
                    self.closed[i] |= d;
                }
            }
            stack.push(i);
        }

        while let Some(i) = stack.pop() {
            let mut o = self.open[i];
            let mut c = self.closed[i];
            if o | c != ALL {
                let unknown = ALL & !(o | c);
                if o.count_ones() == 2 {
                    c |= unknown;
                } else if c.count_ones() == 2 {
                    o |= unknown;
                } else {
                    // Nothing new yet
                    continue;
                }
                self.open[i] = o;
                self.closed[i] = c;
            }

            for d in DIRS {
                let j = self.neighbor(i, d);
                if self.trace[j] {
                    self.learn(j, opposite(d), o & d != 0, &mut stack);
                }
            }
        }
    }

    fn printing_time(&self) -> usize {
        let mut total = 0;
        for r in 0..self.h {
            let row = (r + 1) * self.pw + 1;
            for c in 0..self.w {
                let m = self.open[row + c];
                // COST is 0 for any mask that is not exactly two edges.
                total += COST[m as usize] * (1 + r + 1000 * c);
            }
        }
        total
    }
}

fn shape_mask(b: u8) -> Option<u8> {
    match b {
        b'|' => Some(U | D),
        b'-' => Some(L | R),
        b'F' => Some(D | R),
        b'7' => Some(D | L),
        b'L' => Some(U | R),
        b'J' => Some(U | L),
        _ => None,
    }
}

/// U<->D, R<->L.
fn opposite(d: u8) -> u8 {
    ((d << 2) | (d >> 2)) & ALL
}
