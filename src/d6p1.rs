use anyhow::Result;
use std::cmp::max;
use std::io::BufRead;
use std::iter::{chain, once};
use tap::Pipe;

pub fn solve(reader: impl BufRead) -> Result<()> {
    let answer = reader
        .bytes()
        .collect::<Result<Vec<_>, _>>()?
        .pipe(Grid::parse)
        .center();

    println!("{answer}");
    Ok(())
}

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

    fn center(&self) -> usize {
        // E = 2n(n - 1), so n = (1 + sqrt(1 + 2E)) / 2.
        let n = (1 + 2 * self.edges).isqrt().div_ceil(2);
        let steps = (n - 1) / 2;

        let corner = self.deg.iter().position(|&d| d == 2).expect("no corner");
        let mut current = corner;
        // The two neighbors of `cur` that lie further along the diagonal
        let mut ahead = [self.adj[corner][0], self.adj[corner][1]];

        for _ in 0..steps {
            let next = self.other_common(ahead[0], ahead[1], current);
            // `next` is interior (degree 4). Two neighbors are `ahead`; the other two are the next "ahead" pair.
            let mut k = 0;
            let mut na = [0; 2];
            for v in self.adj[next] {
                if v != ahead[0] && v != ahead[1] {
                    na[k] = v;
                    k += 1;
                }
            }
            ahead = na;
            current = next;
        }

        current
    }

    /// The node other than `not` that is adjacent to both `a` and `b`.
    fn other_common(&self, a: usize, b: usize, not: usize) -> usize {
        let na = &self.adj[a][..self.deg[a] as usize];
        let nb = &self.adj[b][..self.deg[b] as usize];
        *na.iter()
            .find(|&&u| u != not && nb.contains(&u))
            .expect("malformed grid")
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
