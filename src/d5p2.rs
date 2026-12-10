use std::convert::identity;
use std::fmt::Display;

const LIMIT: usize = 9999;

pub fn solve(input: &str) -> impl Display {
    let ops: Vec<_> = input.split_whitespace().map(Op::parse).collect();

    let mut seen = vec![false; LIMIT + 1];
    seen[0] = true;
    let mut total = 0;
    let mut stack = vec![0];

    while let Some(v) = stack.pop() {
        for op in &ops {
            let w = op.apply(v);
            if let Some(slot) = seen.get_mut(w)
                && !*slot
            {
                *slot = true;
                total += w;
                stack.push(w);
            }
        }
    }

    total
}

enum Op {
    /// `[A]`: v * 10^len(A) + A
    Append { scale: usize, val: usize },
    /// `[*A]`
    Mul(usize),
    /// `[/A]`
    Div(usize),
    /// `[d->e]`
    MapDigit { from: usize, to: usize },
    /// `[A->B]` (non-overlapping, left to right)
    Replace { from: String, to: String },
    /// `[oct]`
    Oct,
    /// `[bksp]`
    Bksp,
}

impl Op {
    fn parse(tok: &str) -> Self {
        let t = &tok[1..tok.len() - 1];
        match t {
            "oct" => Op::Oct,
            "bksp" => Op::Bksp,
            _ if let Some(a) = t.strip_prefix('*') => Op::Mul(a.parse().unwrap()),
            _ if let Some(a) = t.strip_prefix('/') => Op::Div(a.parse().unwrap()),
            _ if let Some((a, b)) = t.split_once("->") => {
                if a.len() == 1 && b.len() == 1 {
                    Op::MapDigit {
                        from: a.parse().unwrap(),
                        to: b.parse().unwrap(),
                    }
                } else {
                    Op::Replace {
                        from: a.to_owned(),
                        to: b.to_owned(),
                    }
                }
            }
            #[expect(clippy::cast_possible_truncation)]
            _ => Op::Append {
                scale: 10usize.pow(t.len() as u32),
                val: t.parse().unwrap(),
            },
        }
    }

    fn apply(&self, v: usize) -> usize {
        match *self {
            Op::Append { scale, val } => v * scale + val,
            Op::Mul(a) => v * a,
            Op::Div(a) => v / a,
            Op::MapDigit { from, to } => redigit(v, 10, |d| if d == from { to } else { d }),
            Op::Replace { ref from, ref to } => {
                v.to_string().replace(from, to).parse().unwrap_or(0)
            }
            Op::Oct => redigit(v, 8, identity),
            Op::Bksp => v / 10,
        }
    }
}

/// Reads `v` in base `base` and writes its digits back in decimal, passing each one through `f`.
fn redigit(mut v: usize, base: usize, f: impl Fn(usize) -> usize) -> usize {
    let mut acc = 0;
    let mut place = 1;
    loop {
        acc += f(v % base) * place;
        v /= base;
        if v == 0 {
            return acc;
        }
        place *= 10;
    }
}
