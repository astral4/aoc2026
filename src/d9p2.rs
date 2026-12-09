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

pub struct Board {
    /// Unpadded width.
    w: usize,
    /// Unpadded height
    h: usize,
    /// Padded width (w + 2).
    pw: usize,
    /// Padded; false for '#' and the sentinel border.
    trace: Vec<bool>,
    /// Open-edge mask of each intact trace; 0 for damaged cells.
    shape: Vec<u8>,
    /// Per-cell mask of edges known to be open.
    open: Vec<u8>,
    /// Per-cell mask of edges known to be closed.
    closed: Vec<u8>,
    /// For every cell with at most one open edge (i.e. every path endpoint), the cell at the other end of its path.
    end: Vec<usize>,
    /// For every cell with at most one open edge (i.e. every path endpoint), the number of cells on its path.
    len: Vec<usize>,
    /// Number of trace cells.
    total: usize,
}

impl Board {
    pub fn parse(input: &str) -> Self {
        let rows: Vec<_> = input.lines().map(str::as_bytes).collect();
        let h = rows.len();
        let w = rows.iter().map(|r| r.len()).max().unwrap_or(0);
        let pw = w + 2;
        let n = pw * (h + 2);

        let mut trace = vec![false; n];
        let mut shape = vec![0; n];
        for (r, row) in rows.iter().enumerate() {
            for (c, &b) in row.iter().enumerate() {
                let i = (r + 1) * pw + (c + 1);
                trace[i] = b != b'#';
                shape[i] = shape_mask(b).unwrap_or(0);
            }
        }

        Self {
            w,
            h,
            pw,
            total: trace.iter().filter(|&&t| t).count(),
            trace,
            shape,
            open: vec![0; n],
            closed: vec![0; n],
            end: (0..n).collect(),
            len: vec![1; n],
        }
    }

    /// Run the rules until a fixed point is reached.
    fn deduce(&mut self) {
        let n = self.trace.len();
        let mut stack: Vec<_> = Vec::with_capacity(2 * n);

        for i in 0..n {
            if !self.trace[i] {
                continue;
            }
            for d in DIRS {
                if !self.trace[self.neighbor(i, d)] {
                    self.closed[i] |= d;
                }
            }
            if self.shape[i] == 0 {
                stack.push(i);
            }
        }

        for i in 0..n {
            let m = self.shape[i];
            if m != 0 {
                for d in DIRS {
                    self.set_edge(i, d, m & d != 0, &mut stack);
                }
            }
        }

        // two open -> rest closed; two closed -> rest open
        while let Some(i) = stack.pop() {
            let o = self.open[i];
            let c = self.closed[i];

            let unknown = ALL & !(o | c);
            if unknown == 0 {
                continue;
            }

            let fill = if o.count_ones() == 2 {
                false
            } else if c.count_ones() == 2 {
                true
            } else {
                continue;
            };

            for d in DIRS {
                if unknown & d != 0 {
                    self.set_edge(i, d, fill, &mut stack);
                }
            }
        }
    }

    /// Record edge `d` of cell `i`. Also queues damaged-trace cells. This is a no-op if the edge is already known.
    fn set_edge(&mut self, i: usize, d: u8, is_open: bool, stack: &mut Vec<usize>) {
        if (self.open[i] | self.closed[i]) & d != 0 {
            return;
        }

        let j = self.neighbor(i, d);
        let e = opposite(d);
        if is_open {
            self.open[i] |= d;
            self.open[j] |= e;
        } else {
            self.closed[i] |= d;
            self.closed[j] |= e;
        }
        // Intact traces are already fully known; only damaged cells need re-checking.
        if self.shape[i] == 0 {
            stack.push(i);
        }
        if self.shape[j] == 0 {
            stack.push(j);
        }
        if is_open {
            self.join(i, j, stack);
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

    /// Merge the path ending at `a` with the path ending at `b`.
    /// The merged path's two ends must not be joined directly unless that closes a loop through every trace cell.
    fn join(&mut self, a: usize, b: usize, stack: &mut Vec<usize>) {
        let (ea, eb) = (self.end[a], self.end[b]);
        if ea == b {
            // This edge closed the loop
            return;
        }

        let n = self.len[a] + self.len[b];
        self.end[ea] = eb;
        self.end[eb] = ea;
        self.len[ea] = n;
        self.len[eb] = n;
        if let Some(d) = self.dir_between(ea, eb) {
            // The final loop must contain all trace cells
            self.set_edge(ea, d, n == self.total, stack);
        }
    }

    /// The direction from `a` to `b`. Returns `None` if they are not orthogonal neighbors.
    fn dir_between(&self, a: usize, b: usize) -> Option<u8> {
        if b == a + 1 {
            Some(R)
        } else if a == b + 1 {
            Some(L)
        } else if b == a + self.pw {
            Some(D)
        } else if a == b + self.pw {
            Some(U)
        } else {
            None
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
