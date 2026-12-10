use anyhow::Result;
use std::cmp::max;
use std::io::{Read, read_to_string};
use std::iter::chain;
use std::mem::take;

type Point = (i64, i64);

const QUERY: usize = 2026;
const ANCHORS: [(usize, Point); 3] = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];

pub fn solve(reader: impl Read) -> Result<()> {
    let input = read_to_string(reader)?;
    let (x, y) = Grid::parse(input.as_bytes()).coords(QUERY, &ANCHORS);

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

#[derive(Default)]
struct Grid {
    adj: Vec<[usize; 4]>,
    deg: Vec<u8>,
}

impl Grid {
    fn parse(input: &[u8]) -> Self {
        let mut grid = Self::default();
        let mut head = 0;
        let mut num = 0;
        for &c in chain(input.trim_ascii_end(), b"\n") {
            match c {
                b'0'..=b'9' => num = num * 10 + usize::from(c - b'0'),
                b'-' => head = take(&mut num),
                b',' | b'\n' => grid.link(head, take(&mut num)),
                _ => {}
            }
        }
        grid
    }

    fn link(&mut self, a: usize, b: usize) {
        let m = max(a, b);
        if m >= self.adj.len() {
            self.adj.resize(m + 1, [0; 4]);
            self.deg.resize(m + 1, 0);
        }
        self.adj[a][usize::from(self.deg[a])] = b;
        self.deg[a] += 1;
        self.adj[b][usize::from(self.deg[b])] = a;
        self.deg[b] += 1;
    }

    /// Coordinates of `query` once the grid is transformed so that every anchor is where it should be.
    fn coords(&self, query: usize, anchors: &[(usize, Point)]) -> Point {
        let pos = self.layout();
        #[expect(clippy::cast_possible_wrap)]
        let at = |k: usize| {
            let (x, y) = pos[k].expect("number is not in the grid");
            (x as i64, y as i64)
        };
        let (p0, q0) = (at(anchors[0].0), anchors[0].1);

        // The first anchor fixes the shift for each orientation, and the other anchors must agree.
        // Anchors all on the same row/column/diagonal can fit more than one orientation; in this case, we use the first that works.
        D4.iter()
            .find_map(|&[a, b, c, d]| {
                let turn = |(x, y)| (a * x + b * y, c * x + d * y);
                let (rx, ry) = turn(p0);
                let place = |p| {
                    let (x, y) = turn(p);
                    (x + q0.0 - rx, y + q0.1 - ry)
                };
                anchors
                    .iter()
                    .all(|&(k, q)| place(at(k)) == q)
                    .then(|| place(at(query)))
            })
            .expect("no grid transformation fits the anchors")
    }

    /// `pos[number] = Some((x, y))` with some corner at (0, 0).
    fn layout(&self) -> Vec<Option<(usize, usize)>> {
        let mut pos = vec![None; self.adj.len()];

        let corner = self.deg.iter().position(|&d| d == 2).expect("no corner");
        // Row 0: walk along one edge until the next corner.
        // The next cell is the neighbor we didn't come from that isn't interior (interior cells have degree 4).
        let mut grid = vec![corner, self.adj[corner][0]];
        while let [.., prev, current] = grid[..]
            && self.deg[current] != 2
        {
            let next = *self
                .neighbors(current)
                .iter()
                .find(|&&v| v != prev && self.deg[v] < 4)
                .expect("malformed grid");
            grid.push(next);
        }

        for (x, &v) in grid.iter().enumerate() {
            pos[v] = Some((x, 0));
        }

        // Every later cell is the one neighbor of the cell above it that isn't placed yet.
        // Its left, right and upper neighbors are all in rows that are already done.
        let n = grid.len();
        for i in n..n * n {
            let up = grid[i - n];
            let v = *self
                .neighbors(up)
                .iter()
                .find(|&&v| pos[v].is_none())
                .expect("malformed grid");
            pos[v] = Some((i % n, i / n));
            grid.push(v);
        }

        pos
    }

    fn neighbors(&self, v: usize) -> &[usize] {
        &self.adj[v][..usize::from(self.deg[v])]
    }
}
