use anyhow::{Result, anyhow, bail};
use hashbrown::HashSet;
use std::io::{Read, read_to_string};
use std::mem::swap;
use tap::Pipe;

const DEPTH: usize = 3;

pub fn solve(reader: impl Read) -> Result<()> {
    let ops = read_to_string(reader)?
        .lines()
        .next()
        .ok_or_else(|| anyhow!("empty input"))?
        .pipe(Op::parse_all)?;

    let mut seen = HashSet::new();
    seen.insert(0);
    let mut total = 0u64;
    let mut frontier = vec![0];
    let mut next = Vec::new();

    for level in 1..=DEPTH {
        let last = level == DEPTH;
        seen.reserve(frontier.len() * ops.len());
        for &v in &frontier {
            for op in &ops {
                let Some(w) = op.apply(v) else {
                    bail!("value does not fit in u64")
                };
                if seen.insert(w) {
                    total = total
                        .checked_add(w)
                        .ok_or_else(|| anyhow!("sum does not fit in u64"))?;
                    if !last {
                        next.push(w);
                    }
                }
            }
        }
        if last || next.is_empty() {
            break;
        }
        swap(&mut frontier, &mut next);
        next.clear();
    }

    println!("{total}");
    Ok(())
}

#[derive(Clone, PartialEq, Eq, Hash)]
pub enum Op {
    /// `[A]`: v * 10^len(A) + A
    Append { scale: u64, val: u64 },
    /// `[*A]`
    Mul(u64),
    /// `[/A]`
    Div(u64),
    /// `[d->e]`
    MapDigit { from: u8, to: u8 },
    /// `[A->B]` (non-overlapping, left to right)
    Replace { from: Vec<u8>, to: Vec<u8> },
    /// `[oct]`
    Oct,
    /// `[bksp]`
    Bksp,
}

impl Op {
    fn parse_all(s: &str) -> Result<Vec<Self>> {
        let mut seen = HashSet::new();
        let mut ops = Vec::new();
        for tok in s.split_whitespace() {
            let Some(op) = Op::parse(tok) else {
                bail!("cannot parse operation `{tok}`")
            };
            if seen.insert(op.clone()) {
                ops.push(op);
            }
        }
        Ok(ops)
    }

    fn parse(tok: &str) -> Option<Self> {
        let t = tok.trim().strip_prefix('[')?.strip_suffix(']')?;
        Some(match t {
            "oct" => Op::Oct,
            "bksp" => Op::Bksp,
            _ if t.starts_with('*') => Op::Mul(t[1..].parse().ok()?),
            _ if t.starts_with('/') => match t[1..].parse().ok()? {
                0 => return None,
                a => Op::Div(a),
            },
            _ if t.contains("->") => {
                let (a, b) = t.split_once("->").unwrap();
                let from = digit_vec(a).filter(|v| !v.is_empty())?;
                let to = digit_vec(b)?;
                if from.len() == 1 && to.len() == 1 {
                    Op::MapDigit {
                        from: from[0],
                        to: to[0],
                    }
                } else {
                    Op::Replace { from, to }
                }
            }
            _ => {
                let val = t.parse().ok()?;
                #[expect(clippy::cast_possible_truncation)]
                let scale = 10u64.checked_pow(t.len() as u32)?;
                Op::Append { scale, val }
            }
        })
    }

    fn apply(&self, v: u64) -> Option<u64> {
        match *self {
            Op::Append { scale, val } => v.checked_mul(scale)?.checked_add(val),
            Op::Mul(a) => v.checked_mul(a),
            Op::Div(a) => Some(v / a),
            Op::MapDigit { from, to } => map_digit(v, from, to),
            Op::Replace { ref from, ref to } => replace(v, from, to),
            Op::Oct => oct(v),
            Op::Bksp => Some(v / 10),
        }
    }
}

fn digit_vec(s: &str) -> Option<Vec<u8>> {
    s.bytes()
        .map(|b| b.is_ascii_digit().then(|| b - b'0'))
        .collect()
}

fn map_digit(v: u64, from: u8, to: u8) -> Option<u64> {
    let mut buf = [0; 20];
    let s = to_digits(v, &mut buf);
    let digits = &buf[s..];
    if !digits.contains(&from) {
        return Some(v);
    }
    let checked = digits.len() > 19; // 10^19 - 1 < 2^64
    let mut acc = 0;
    for &d in digits {
        acc = push_digit(acc, if d == from { to } else { d }, checked)?;
    }
    Some(acc)
}

fn replace(v: u64, from: &[u8], to: &[u8]) -> Option<u64> {
    let mut buf = [0; 20];
    let s = to_digits(v, &mut buf);
    let digits = &buf[s..];
    let mut acc = 0;
    let mut i = 0;
    while i < digits.len() {
        if digits[i..].starts_with(from) {
            for &x in to {
                acc = push_digit(acc, x, true)?;
            }
            i += from.len();
        } else {
            acc = push_digit(acc, digits[i], true)?;
            i += 1;
        }
    }
    Some(acc)
}

fn oct(v: u64) -> Option<u64> {
    let n = v.bit_width().div_ceil(3).max(1);
    let checked = n > 19;
    let mut acc = 0u64;
    for k in (0..n).rev() {
        acc = push_digit(acc, ((v >> (3 * k)) & 7) as u8, checked)?;
    }
    Some(acc)
}

fn to_digits(mut v: u64, buf: &mut [u8; 20]) -> usize {
    let mut i = buf.len();
    loop {
        i -= 1;
        buf[i] = (v % 10) as u8;
        v /= 10;
        if v == 0 {
            break;
        }
    }
    i
}

fn push_digit(acc: u64, d: u8, checked: bool) -> Option<u64> {
    if checked {
        acc.checked_mul(10)?.checked_add(u64::from(d))
    } else {
        Some(acc * 10 + u64::from(d))
    }
}
