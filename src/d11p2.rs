use std::cmp::Ordering;
use std::fmt::Display;
use std::mem::swap;

const TARGET: i64 = 2026;

pub fn solve(input: &str) -> impl Display {
    let bytes = input.as_bytes();
    let mut program = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        program.push(parse_line(bytes, &mut i));
    }

    // Each step changes |acc| by at most |X|. So, if f(n) = target, then |n| <= |target| + sum|X|.
    let bound = TARGET.abs()
        + program
            .iter()
            .map(|&(Map::Shift(x) | Map::Reflect(x), _)| x.abs())
            .sum::<i64>();

    let mut cov = Coverage::new(bound, program.len());
    for &(op, cond) in &program {
        cov.step(op, cond);
    }
    cov.count(TARGET)
}

fn parse_line(bytes: &[u8], i: &mut usize) -> (Map, Cond) {
    *i += "acc = ".len();
    let op = if bytes[*i] == b'a' {
        *i += "acc + ".len();
        Map::Shift(parse_int(bytes, i))
    } else {
        let x = parse_int(bytes, i);
        *i += " - acc".len();
        Map::Reflect(x)
    };

    let cond = if bytes.get(*i) == Some(&b' ') {
        let less = bytes[*i + " if acc ".len()] == b'<';
        *i += " if acc < ".len();
        let y = parse_int(bytes, i);
        if less { Cond::Lt(y) } else { Cond::Gt(y) }
    } else {
        Cond::Always
    };

    *i += 1; // newline

    (op, cond)
}

/// Parses an integer starting at `bytes[*i]` and advances `*i` past it.
fn parse_int(bytes: &[u8], i: &mut usize) -> i64 {
    let neg = bytes[*i] == b'-';
    *i += usize::from(neg);

    let mut n = 0;
    while let Some(&b) = bytes.get(*i)
        && b.is_ascii_digit()
    {
        n = n * 10 + i64::from(b - b'0');
        *i += 1;
    }
    if neg { -n } else { n }
}

/// `(key, delta)`
type Entry = (i64, i64);

#[derive(Clone, Copy)]
enum Map {
    Shift(i64),   // v -> v + a
    Reflect(i64), // v -> a - v
}

#[derive(Clone, Copy)]
enum Cond {
    Always,
    Lt(i64), // if acc < Y
    Gt(i64), // if acc > Y
}

impl Map {
    fn apply(self, v: i64) -> i64 {
        match self {
            Map::Shift(a) => v + a,
            Map::Reflect(a) => a - v,
        }
    }

    fn boundary(self, b: i64) -> i64 {
        match self {
            Map::Shift(a) => b + a,
            Map::Reflect(a) => a + 1 - b,
        }
    }

    /// Moves a difference-list entry.
    fn entry(self, (k, d): Entry) -> Entry {
        match self {
            Map::Shift(_) => (self.boundary(k), d),
            Map::Reflect(_) => (self.boundary(k), -d),
        }
    }

    fn inverse(self) -> Self {
        match self {
            Map::Shift(a) => Map::Shift(-a),
            Map::Reflect(a) => Map::Reflect(a),
        }
    }

    /// `self` applied after `inner`.
    fn after(self, inner: Self) -> Self {
        match (self, inner) {
            (Map::Shift(a), Map::Shift(b)) => Map::Shift(a + b),
            (Map::Shift(a), Map::Reflect(b)) => Map::Reflect(a + b),
            (Map::Reflect(a), Map::Shift(b)) => Map::Reflect(a - b),
            (Map::Reflect(a), Map::Reflect(b)) => Map::Shift(a - b),
        }
    }
}

/// How many starting values map to each accumulator value.
struct Coverage {
    /// A sorted difference list over stored coordinates.
    list: Vec<Entry>,
    /// Takes stored coordinates to accumulator values.
    frame: Map,
    // Scratch buffers
    side: Vec<Entry>,
    out: Vec<Entry>,
}

impl Coverage {
    /// One starting value for each accumulator value in `-bound..=bound`.
    fn new(bound: i64, steps: usize) -> Self {
        // Each step adds at most two entries
        let cap = 2 * steps + 2;

        let mut list = Vec::with_capacity(cap);
        list.extend([(-bound, 1), (bound + 1, -1)]);

        Self {
            list,
            frame: Map::Shift(0),
            side: Vec::with_capacity(cap),
            out: Vec::with_capacity(cap),
        }
    }

    fn step(&mut self, op: Map, cond: Cond) {
        // The instruction applies to values `< z` or to values `>= z`.
        let (z, below_moves) = match cond {
            Cond::Always => {
                self.frame = op.after(self.frame);
                return;
            }
            Cond::Lt(y) => (y, true),
            Cond::Gt(y) => (y + 1, false),
        };

        let Self {
            list,
            frame,
            side,
            out,
        } = self;

        // Split at `t` in stored coordinates, where the instruction is `map`.
        let inv = frame.inverse();
        let t = inv.boundary(z);
        let lo_moves = below_moves != matches!(frame, Map::Reflect(_));
        let mut map = inv.after(op.after(*frame));
        let (lo, hi) = list.split_at(list.partition_point(|&(k, _)| k < t));

        // Rewrite only the smaller part. If it stays put, apply the instruction to the frame instead and undo it on that part.
        let small_is_lo = lo.len() <= hi.len();
        let (small, large) = if small_is_lo { (lo, hi) } else { (hi, lo) };
        if small_is_lo != lo_moves {
            *frame = op.after(*frame);
            map = map.inverse();
        }

        // Walk the smaller part toward `t`, mapping it, then cut it off there with an entry that makes its deltas sum to zero.
        // The larger part gets the opposite entry.
        side.clear();
        if small_is_lo {
            side.extend(lo.iter().map(|&e| map.entry(e)));
        } else {
            side.extend(hi.iter().rev().map(|&e| map.entry(e)));
        }
        let cut = -small.iter().map(|&(_, d)| d).sum::<i64>();
        push(side, map.entry((t, cut)));
        if small_is_lo != matches!(map, Map::Shift(_)) {
            // Built in descending order
            side.reverse();
        }
        insert(side, (t, -cut));

        merge(out, large, side);
        swap(list, out);
    }

    fn count(&self, v: i64) -> i64 {
        let u = self.frame.inverse().apply(v);
        self.list
            .iter()
            .take_while(|&&(k, _)| k <= u)
            .map(|&(_, d)| d)
            .sum()
    }
}

/// Appends an entry to a sorted difference list, combining equal keys and dropping zeros.
/// The new key must be greater than or equal to the last key.
fn push(list: &mut Vec<Entry>, (k, d): Entry) {
    match list.last_mut() {
        Some(prev) if prev.0 == k => {
            prev.1 += d;
            if prev.1 == 0 {
                list.pop();
            }
        }
        _ if d != 0 => list.push((k, d)),
        _ => {}
    }
}

/// Adds an entry to a sorted difference list, combining equal keys and dropping zeros.
fn insert(list: &mut Vec<Entry>, (k, d): Entry) {
    if d == 0 {
        return;
    }
    match list.binary_search_by_key(&k, |&(k, _)| k) {
        Ok(j) => {
            list[j].1 += d;
            if list[j].1 == 0 {
                list.remove(j);
            }
        }
        Err(j) => list.insert(j, (k, d)),
    }
}

/// Writes the sum of two difference lists to `out`.
fn merge(out: &mut Vec<Entry>, a: &[Entry], b: &[Entry]) {
    out.clear();
    let mut i = 0;
    let mut j = 0;
    while i < a.len() && j < b.len() {
        let (ka, da) = a[i];
        let (kb, db) = b[j];
        match ka.cmp(&kb) {
            Ordering::Less => {
                out.push((ka, da));
                i += 1;
            }
            Ordering::Greater => {
                out.push((kb, db));
                j += 1;
            }
            Ordering::Equal => {
                if da + db != 0 {
                    out.push((ka, da + db));
                }
                i += 1;
                j += 1;
            }
        }
    }
    out.extend_from_slice(&a[i..]);
    out.extend_from_slice(&b[j..]);
}
