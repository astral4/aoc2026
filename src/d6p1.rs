use anyhow::Result;
use std::cmp::max;
use std::io::{Read, read_to_string};
use std::iter::chain;
use std::mem::take;

pub fn solve(reader: impl Read) -> Result<()> {
    let input = read_to_string(reader)?;
    let answer = Grid::parse(input.as_bytes()).center();

    println!("{answer}");
    Ok(())
}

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

    fn center(&self) -> usize {
        // The grid has n^2 cells.
        let n = self.deg.iter().filter(|&&d| d > 0).count().isqrt();

        let corner = self.deg.iter().position(|&d| d == 2).expect("no corner");
        let mut current = corner;
        // The two neighbors of `current` that lie further along the diagonal
        let mut ahead = [self.adj[corner][0], self.adj[corner][1]];

        for _ in 0..(n - 1) / 2 {
            let next = self.other_common(ahead, current);
            // `next` is interior (degree 4). Two neighbors are `ahead`; the other two are the next "ahead" pair.
            let mut rest = self.adj[next].into_iter().filter(|v| !ahead.contains(v));
            ahead = [rest.next().unwrap(), rest.next().unwrap()];
            current = next;
        }

        current
    }

    /// The node other than `not` that is adjacent to both `a` and `b`.
    fn other_common(&self, [a, b]: [usize; 2], not: usize) -> usize {
        *self
            .neighbors(a)
            .iter()
            .find(|&&u| u != not && self.neighbors(b).contains(&u))
            .expect("malformed grid")
    }

    fn neighbors(&self, v: usize) -> &[usize] {
        &self.adj[v][..usize::from(self.deg[v])]
    }
}
