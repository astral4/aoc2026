use std::fmt::Display;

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

    // An unsorted difference list for how many starting values map to each accumulator value.
    let mut list = Vec::with_capacity(2 * program.len() + 2);
    // Initially, there is one starting value for each accumulator value in `-bound..=bound`.
    list.extend([(-bound, 1), (bound + 1, -1)]);

    for (op, cond) in program {
        let Some((z, below_moves)) = cond else {
            for e in &mut list {
                *e = op.entry(*e);
            }
            continue;
        };

        let mut below_sum = 0;
        for e in &mut list {
            let below = e.0 < z;
            if below {
                below_sum += e.1;
            }
            if below == below_moves {
                *e = op.entry(*e);
            }
        }

        // Cut the two sides apart at `z` so that each side's deltas sum to zero.
        // The side below ends with `(z, -below_sum)`; the side above starts with `(z, below_sum)`.
        let (moving, staying) = if below_moves {
            (-below_sum, below_sum)
        } else {
            (below_sum, -below_sum)
        };
        list.push(op.entry((z, moving)));
        list.push((z, staying));
    }

    list.iter()
        .filter(|&&(k, _)| k <= TARGET)
        .map(|&(_, d)| d)
        .sum::<i64>()
}

/// Returns the line's map and, if it is a conditional instruction, `(z, below)`.
/// The map applies to values `< z` if `below` and to values `>= z` otherwise.
fn parse_line(bytes: &[u8], i: &mut usize) -> (Map, Option<(i64, bool)>) {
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
        *i += " if acc ".len();
        let less = bytes[*i] == b'<';
        *i += "< ".len();
        let y = parse_int(bytes, i);
        Some(if less { (y, true) } else { (y + 1, false) })
    } else {
        None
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

impl Map {
    /// Moves a difference-list entry.
    fn entry(self, (k, d): Entry) -> Entry {
        match self {
            Map::Shift(a) => (k + a, d),
            Map::Reflect(a) => (a + 1 - k, -d),
        }
    }
}
