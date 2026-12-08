use anyhow::{Result, anyhow, bail};
use std::cmp::max;
use std::io::BufRead;
use std::iter::{chain, once};
use tap::Pipe;

const QUERY: usize = 2026;
const ANCHORS: [(usize, (i64, i64)); 3] = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];

pub fn solve(reader: impl BufRead) -> Result<()> {
    let (x, y) = reader
        .bytes()
        .collect::<Result<Vec<_>, _>>()?
        .pipe(Grid::parse)
        .coords(QUERY, &ANCHORS)?;

    println!("{x},{y}");
    Ok(())
}

/// The 8 symmetries of the square as [a, b, c, d]. (x, y) -> (ax + by, cx + dy).
const D4: [[i64; 4]; 8] = [
    [1, 0, 0, 1],
    [0, -1, 1, 0],
    [-1, 0, 0, -1],
    [0, 1, -1, 0],
    [1, 0, 0, -1],
    [-1, 0, 0, 1],
    [0, 1, 1, 0],
    [0, -1, -1, 0],
];

const UNPLACED: (usize, usize) = (usize::MAX, usize::MAX);

struct Grid {
    adj: Vec<[usize; 4]>,
    deg: Vec<u8>,
    edges: usize,
}

impl Grid {
    fn parse(input: Vec<u8>) -> Self {
        let mut adj = Vec::new();
        let mut deg = Vec::new();
        let mut edges = 0;
        let mut head = 0;
        let mut num = 0;
        let mut in_num = false;

        for c in chain(input, once(b'\n')) {
            match c {
                b'0'..=b'9' => {
                    num = num * 10 + (c - b'0') as usize;
                    in_num = true;
                }
                b'-' => {
                    head = num;
                    num = 0;
                    in_num = false;
                }
                b',' | b'\n' => {
                    if in_num {
                        link(&mut adj, &mut deg, head, num);
                        edges += 1;
                    }
                    num = 0;
                    in_num = false;
                }
                _ => {}
            }
        }
        Self { adj, deg, edges }
    }

    /// Coordinates of `query` once the grid is transformed so that every anchor is where it should be.
    fn coords(&self, query: usize, anchors: &[(usize, (i64, i64))]) -> Result<(i64, i64)> {
        let pos = self.layout();

        let at = |k| -> Result<_> {
            let &(x, y) = pos
                .get(k)
                .filter(|&&p| p != UNPLACED)
                .ok_or_else(|| anyhow!("{k} is not in the grid"))?;
            #[expect(clippy::cast_possible_wrap)]
            Ok((x as i64, y as i64))
        };

        let fixed = anchors
            .iter()
            .map(|&(k, target)| Ok((at(k)?, target)))
            .collect::<Result<Vec<_>>>()?;
        let &(p0, q0) = fixed
            .first()
            .ok_or_else(|| anyhow!("need at least one anchor"))?;

        // The first anchor fixes the shift for each orientation, and the other anchors must agree.
        // Anchors all on the same row/column/diagonal can fit more than one orientation; in this case, we use the first that works.
        for [a, b, c, d] in D4 {
            let turn = |(x, y)| (a * x + b * y, c * x + d * y);
            let (rx, ry) = turn(p0);
            let place = |p| {
                let (x, y) = turn(p);
                (x + q0.0 - rx, y + q0.1 - ry)
            };
            if fixed.iter().all(|&(p, q)| place(p) == q) {
                return Ok(place(at(query)?));
            }
        }
        bail!("no grid transformation fits the anchors")
    }

    /// `pos[number] = (x, y)` with some corner at (0, 0).
    fn layout(&self) -> Vec<(usize, usize)> {
        // E = 2n(n - 1), so n = (1 + sqrt(1 + 2E)) / 2.
        let n = (1 + 2 * self.edges).isqrt().div_ceil(2);

        let mut pos = vec![UNPLACED; self.adj.len()];
        let corner = self.deg.iter().position(|&d| d == 2).expect("no corner");
        // Row 0: walk along one edge.
        // The next cell is the neighbor we didn't come from that isn't interior (interior cells have degree 4).
        let mut grid = Vec::with_capacity(n * n);
        grid.push(corner);
        grid.push(self.adj[corner][0]);
        while grid.len() < n {
            let prev = grid[grid.len() - 2];
            let current = grid[grid.len() - 1];
            let next = *self
                .neighbors(current)
                .iter()
                .find(|&&v| v != prev && self.deg[v] < 4)
                .expect("malformed grid");
            grid.push(next);
        }
        for (x, &v) in grid.iter().enumerate() {
            pos[v] = (x, 0);
        }

        // Every later cell is the one neighbor of the cell above it that isn't placed yet.
        // Its left, right and upper neighbors are all in rows that are already done.
        for i in n..n * n {
            let up = grid[i - n];
            let v = *self
                .neighbors(up)
                .iter()
                .find(|&&v| pos[v] == UNPLACED)
                .expect("malformed grid");
            pos[v] = (i % n, i / n);
            grid.push(v);
        }

        pos
    }

    fn neighbors(&self, v: usize) -> &[usize] {
        &self.adj[v][..self.deg[v] as usize]
    }
}

fn link(adj: &mut Vec<[usize; 4]>, deg: &mut Vec<u8>, a: usize, b: usize) {
    let m = max(a, b);
    if m >= adj.len() {
        adj.resize(m + 1, [0; 4]);
        deg.resize(m + 1, 0);
    }
    adj[a][deg[a] as usize] = b;
    deg[a] += 1;
    adj[b][deg[b] as usize] = a;
    deg[b] += 1;
}
