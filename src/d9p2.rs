use anyhow::Result;
use std::io::{Read, read_to_string};
use std::iter::zip;

const U: u8 = 1;
const R: u8 = 2;
const D: u8 = 4;
const L: u8 = 8;
const ALL: u8 = 15;
const WALL: u8 = ALL << 4;

/// Initial state of each input byte that is not a damaged trace. Nothing is known yet about a damaged trace.
const CELLS: [(u8, u8); 9] = [
    (b'#', WALL),
    (b'\n', WALL),
    (b'\r', WALL),
    (b'|', intact(U | D)),
    (b'-', intact(L | R)),
    (b'F', intact(D | R)),
    (b'7', intact(D | L)),
    (b'L', intact(U | R)),
    (b'J', intact(U | L)),
];

/// The state after applying the rules to a cell (two open -> rest closed; two closed -> rest open).
const NEXT: [u8; 256] = {
    let mut t = [0; 256];
    let mut s = 0;
    loop {
        let (open, closed) = (s & ALL, s >> 4);
        let unknown = ALL & !(open | closed);
        t[s as usize] = if open.count_ones() == 2 {
            s | (unknown << 4)
        } else if closed.count_ones() == 2 {
            s | unknown
        } else {
            s
        };
        if s == u8::MAX {
            break;
        }
        s += 1;
    }
    t
};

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

    let mut board = Board::parse(&input);
    board.deduce();
    let answer = board.printing_time();

    println!("{answer}");
    Ok(())
}

struct Board {
    /// Distance between vertically adjacent cells.
    stride: usize,
    /// For each cell: low nibble = edges known to be open; high nibble = edges known to be closed.
    /// Padded with a row of walls above and below.
    state: Vec<u8>,
    /// For every path endpoint, the cell at the other end.
    end: Vec<usize>,
    /// The number of separate paths.
    paths: usize,
    /// FIFO queue of cells. A cell is enqueued when it first becomes ready.
    queue: Vec<usize>,
    /// The number of cells ever enqueued.
    tail: usize,
}

impl Board {
    fn parse(input: &str) -> Self {
        let bytes = input.as_bytes();
        let line = bytes
            .iter()
            .position(|&b| b == b'\n')
            .unwrap_or(bytes.len());
        let stride = line + 1;
        let n = (bytes.len().div_ceil(stride) + 2) * stride;

        let mut raw = vec![WALL; n];
        let mut paths = 0;
        for (s, &b) in zip(&mut raw[stride..], bytes) {
            // Get the initial state of `b`
            *s = CELLS
                .iter()
                .fold(0, |s, &(c, v)| s | if b == c { v } else { 0 });
            paths += usize::from(*s != WALL);
        }

        // Neighbors are read from the separate `raw` copy so that the loop has no dependency between iterations and vectorizes.
        let mut state = raw.clone();
        let len = n - 2 * stride;
        let up = &raw[..len];
        let down = &raw[2 * stride..];
        let left = &raw[stride - 1..][..len];
        let right = &raw[stride + 1..][..len];
        for (i, s) in state[stride..][..len].iter_mut().enumerate() {
            *s |= (flipped_state(up[i]) & edge_state(U))
                | (flipped_state(down[i]) & edge_state(D))
                | (flipped_state(left[i]) & edge_state(L))
                | (flipped_state(right[i]) & edge_state(R));
        }

        Self {
            stride,
            state,
            end: (0..n).collect(),
            paths,
            queue: vec![0; n],
            tail: 0,
        }
    }

    /// Run the rules until a fixed point is reached.
    fn deduce(&mut self) {
        let stride = self.stride;
        let n = self.state.len();

        // Open edges whose paths need to be joined. The ID is 2i for i <-> i + 1 and 2i + 1 for i <-> i + stride.
        // An edge is added when it is first known to be open.
        let mut edges = vec![0; n];
        let mut edges_tail = 0;

        for i in 0..n {
            let s = self.state[i];
            self.queue[self.tail] = i;
            self.tail += usize::from(ready(s));
            edges[edges_tail] = 2 * i;
            edges_tail += usize::from(s & R != 0);
            edges[edges_tail] = 2 * i + 1;
            edges_tail += usize::from(s & D != 0);
        }

        // Alternate between applying the cell rules and joining paths until there is nothing left to do.
        let mut head = 0;
        let mut edges_head = 0;
        while head < self.tail || edges_head < edges_tail {
            while head < self.tail {
                let i = self.queue[head];
                head += 1;
                let s = self.state[i];
                let t = NEXT[usize::from(s)];
                self.state[i] = t;

                // Every newly decided edge leads to a damaged trace, since edges to anything else are already known.
                // Telling all four neighbors avoids branching.
                let decided = t ^ s;
                let flipped = flipped_state(decided);
                for (j, bits) in [
                    (i - stride, flipped & edge_state(D)),
                    (i + 1, flipped & edge_state(L)),
                    (i + stride, flipped & edge_state(U)),
                    (i - 1, flipped & edge_state(R)),
                ] {
                    self.learn(j, bits);
                }

                for (id, d) in [
                    (2 * (i - stride) + 1, U),
                    (2 * i, R),
                    (2 * i + 1, D),
                    (2 * (i - 1), L),
                ] {
                    edges[edges_tail] = id;
                    edges_tail += usize::from(decided & d != 0);
                }
            }

            while edges_head < edges_tail {
                let id = edges[edges_head];
                edges_head += 1;
                let a = id / 2;
                let b = a + if id.is_multiple_of(2) { 1 } else { stride };
                self.join(a, b);
            }
        }
    }

    /// Merge the path ending at `a` with the path ending at `b`.
    fn join(&mut self, a: usize, b: usize) {
        let (ea, eb) = (self.end[a], self.end[b]);
        if ea == b {
            // This edge closed the loop
            return;
        }

        self.end[ea] = eb;
        self.end[eb] = ea;
        self.paths -= 1;

        // An edge between the merged path's ends would close a loop.
        // The loop must contain every trace cell, so while other paths remain, that edge is closed.
        if self.paths > 1 {
            let (lo, hi) = if ea < eb { (ea, eb) } else { (eb, ea) };
            let (dlo, dhi) = if hi == lo + 1 {
                (R, L)
            } else if hi == lo + self.stride {
                (D, U)
            } else {
                return;
            };
            // Skip an edge that is already known.
            if self.state[lo] & edge_state(dlo) == 0 {
                self.learn(lo, dlo << 4);
                self.learn(hi, dhi << 4);
            }
        }
    }

    /// Add `bits` to the state of cell `i`. Also enqueues `i` if this makes it ready.
    fn learn(&mut self, i: usize, bits: u8) {
        let old = self.state[i];
        let new = old | bits;
        self.state[i] = new;
        self.queue[self.tail] = i;
        self.tail += usize::from(ready(new) & !ready(old));
    }

    fn printing_time(&self) -> usize {
        let mut total = 0;
        // Row r of the padded board is row r - 1 of the input, so r is already the 1-based row number.
        for (r, row) in self.state.chunks_exact(self.stride).enumerate() {
            for (c, &s) in row.iter().enumerate() {
                // COST is 0 for any mask that is not exactly two edges.
                total += COST[usize::from(s & ALL)] * (r + 1000 * c);
            }
        }
        total
    }
}

/// The state of an intact trace whose open edges are `mask`.
const fn intact(mask: u8) -> u8 {
    mask | ((ALL ^ mask) << 4)
}

/// The state as seen from across each edge (U <-> D and R <-> L).
const fn flipped_state(s: u8) -> u8 {
    ((s << 2) & edge_state(D | L)) | ((s >> 2) & edge_state(U | R))
}

/// The state for edge `d`.
const fn edge_state(d: u8) -> u8 {
    d | (d << 4)
}

/// Whether the rules can decide more of a cell's edges.
fn ready(s: u8) -> bool {
    NEXT[usize::from(s)] != s
}
