use anyhow::{Result, anyhow, bail};
use hashbrown::HashMap;
use std::cmp::Ordering;
use std::io::{Read, read_to_string};
use std::mem::swap;

type Point = (i64, i64);
/// A sparse linear combination of names sorted by name index.
type Row = Vec<(usize, i64)>;
/// A row with its right-hand side.
type Pivot = (Row, [i64; 2]);

const TARGET: &str = "X";

pub fn solve(reader: impl Read) -> Result<()> {
    let input = read_to_string(reader)?;

    let mut ids: HashMap<_, _> = HashMap::from([(TARGET, 0)]);

    let mut id = |name| {
        let next = ids.len();
        *ids.entry(name).or_insert(next)
    };

    // pivots[i] = the reduced row whose highest-index name is i (if any).
    let mut pivots: Vec<Option<Pivot>> = Vec::new();
    let mut scratch = Row::new();

    for line in input.lines() {
        let (name, def) = line
            .split_once(' ')
            .and_then(|(name, rest)| Some((name, parse(rest)?)))
            .ok_or_else(|| anyhow!("malformed line: {line}"))?;

        let this = id(name);
        let (terms, mut rhs) = match def {
            Def::At((x, y)) => (vec![(this, 1)], [x, y]),
            Def::Offset(base, (dx, dy)) => (vec![(this, 1), (id(base), -1)], [dx, dy]),
            Def::Between(left, right) => (vec![(this, 2), (id(left), -1), (id(right), -1)], [0, 0]),
        };
        let mut row = collect_terms(terms);

        if let Some(&(max, _)) = row.last()
            && max >= pivots.len()
        {
            pivots.resize(max + 1, None);
        }

        // Eliminate the highest-index name until the row is empty or leads with a new name.
        // To stay in integers, we scale the row instead of dividing by the pivot's leading coefficient.
        // If the leading coefficients are c (row) and p (pivot), and g = gcd(c, p), then row <- (p/g) * row - (c/g) * pivot.
        loop {
            reduce(&mut row, &mut rhs);
            let Some(&(lead, coeff)) = row.last() else {
                if rhs != [0, 0] {
                    bail!("inconsistent equation: {line}");
                }
                break;
            };
            if let Some((pivot, pivot_rhs)) = &pivots[lead] {
                let pivot_coeff = pivot.last().expect("pivot rows are nonempty").1;
                let g = gcd(coeff, pivot_coeff);
                let (p, c) = (pivot_coeff / g, coeff / g);
                sub_scaled(&row, p, c, pivot, &mut scratch);
                swap(&mut row, &mut scratch);
                rhs = [p * rhs[0] - c * pivot_rhs[0], p * rhs[1] - c * pivot_rhs[1]];
            } else {
                pivots[lead] = Some((row, rhs));
                break;
            }
        }
    }

    // A row leading with index 0 contains nothing else, so it reads `a * TARGET = rhs`.
    let Some(Some((row, [x, y]))) = pivots.first() else {
        bail!("position of {TARGET} is not uniquely determined")
    };
    let a = row[0].1;
    if x % a != 0 || y % a != 0 {
        bail!("non-integer coordinates: {TARGET}");
    }
    let (x, y) = (x / a, y / a);

    println!("{x},{y}");
    Ok(())
}

#[derive(Clone, Copy)]
enum Def<'a> {
    At(Point),
    Offset(&'a str, Point),
    Between(&'a str, &'a str),
}

fn parse(rest: &str) -> Option<Def<'_>> {
    let rest = rest.strip_prefix("is ")?;
    if let Some(coords) = rest.strip_prefix("at ") {
        Some(Def::At(pair(coords)?))
    } else if let Some(names) = rest.strip_prefix("between ") {
        let (a, b) = names.split_once(" and ")?;
        Some(Def::Between(a.trim(), b.trim()))
    } else {
        let (delta, base) = rest.split_once(" from ")?;
        Some(Def::Offset(base.trim(), pair(delta)?))
    }
}

fn pair(s: &str) -> Option<Point> {
    let (x, y) = s.trim().split_once(',')?;
    Some((x.trim().parse().ok()?, y.trim().parse().ok()?))
}

/// Sorts terms by name index, combines repeated names, and drops zero terms (e.g. `A is between A and B` reduces to `A - B = 0`).
fn collect_terms(mut terms: Vec<(usize, i64)>) -> Row {
    terms.sort_unstable_by_key(|&(i, _)| i);
    terms.dedup_by(|cur, prev| {
        cur.0 == prev.0 && {
            prev.1 += cur.1;
            true
        }
    });
    terms.into_iter().filter(|&(_, c)| c != 0).collect()
}

/// Sets `out` to `p * row - c * other`, dropping zero terms. Both rows must be sorted by name index.
fn sub_scaled(row: &[(usize, i64)], p: i64, c: i64, other: &[(usize, i64)], out: &mut Row) {
    out.clear();
    let mut lhs = row.iter().peekable();
    let mut rhs = other.iter().peekable();
    loop {
        let order = match (lhs.peek(), rhs.peek()) {
            (None, None) => break,
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (Some((l, _)), Some((r, _))) => l.cmp(r),
        };
        let term = match order {
            Ordering::Less => {
                let &(idx, coeff) = lhs.next().unwrap();
                (idx, p * coeff)
            }
            Ordering::Greater => {
                let &(idx, other_coeff) = rhs.next().unwrap();
                (idx, -c * other_coeff)
            }
            Ordering::Equal => {
                let &(idx, coeff) = lhs.next().unwrap();
                let &(_, other_coeff) = rhs.next().unwrap();
                (idx, p * coeff - c * other_coeff)
            }
        };
        if term.1 != 0 {
            out.push(term);
        }
    }
}

/// Divides the row and its right-hand side by the gcd of all of their entries.
fn reduce(row: &mut Row, rhs: &mut [i64; 2]) {
    let mut g = 0;
    for &(_, c) in row.iter() {
        g = gcd(g, c);
        if g == 1 {
            return;
        }
    }
    g = gcd(gcd(g, rhs[0]), rhs[1]);
    if g > 1 {
        for (_, c) in row.iter_mut() {
            *c /= g;
        }
        rhs[0] /= g;
        rhs[1] /= g;
    }
}

fn gcd(a: i64, b: i64) -> i64 {
    let (mut a, mut b) = (a.unsigned_abs(), b.unsigned_abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a.cast_signed()
}
