use anyhow::Result;
use std::convert::identity;
use std::io::{Read, read_to_string};

const LIMIT: usize = 9999;

pub fn solve(reader: impl Read) -> Result<()> {
    let input = read_to_string(reader)?;
    let ops: Vec<_> = input.split_whitespace().map(Op::parse).collect();

    let mut seen = vec![false; LIMIT + 1];
    seen[0] = true;
    let mut total = 0;
    let mut stack = vec![0];

    while let Some(v) = stack.pop() {
        for op in &ops {
            let w = op.apply(v);
            if let Some(slot) = usize::try_from(w).ok().and_then(|i| seen.get_mut(i))
                && !*slot
            {
                *slot = true;
                total += w;
                stack.push(w);
            }
        }
    }

    println!("{total}");
    Ok(())
}

enum Op {
    /// `[A]`: v * 10^len(A) + A
    Append { scale: u64, val: u64 },
    /// `[*A]`
    Mul(u64),
    /// `[/A]`
    Div(u64),
    /// `[d->e]`
    MapDigit { from: u64, to: u64 },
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
                scale: 10u64.pow(t.len() as u32),
                val: t.parse().unwrap(),
            },
        }
    }

    fn apply(&self, v: u64) -> u64 {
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
fn redigit(mut v: u64, base: u64, f: impl Fn(u64) -> u64) -> u64 {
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
