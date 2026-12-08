use anyhow::{Result, anyhow, bail};
use hashbrown::HashMap;
use num_rational::Rational64;
use std::cmp::Ordering;
use std::io::{BufRead, read_to_string};
use std::mem::swap;

type Point = (i64, i64);
/// A sparse linear combination of names sorted by name index.
type Row = Vec<(usize, Rational64)>;
/// A row whose highest-index term has coefficient 1, with its right-hand side.
type Pivot = (Row, [Rational64; 2]);

const TARGET: &str = "X";

pub fn solve(reader: impl BufRead) -> Result<()> {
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
        let (terms, rhs) = match def {
            Def::At((x, y)) => (vec![(this, 1)], [x, y]),
            Def::Offset(base, (dx, dy)) => (vec![(this, 1), (id(base), -1)], [dx, dy]),
            Def::Between(left, right) => (vec![(this, 2), (id(left), -1), (id(right), -1)], [0, 0]),
        };
        let mut row = collect_terms(terms);
        let mut rhs = rhs.map(Rational64::from);

        if let Some(&(max, _)) = row.last()
            && max >= pivots.len()
        {
            pivots.resize(max + 1, None);
        }

        // Eliminate the highest-index name until the row is empty or leads with a new name.
        loop {
            let Some(&(lead, coeff)) = row.last() else {
                if rhs.iter().any(|r| *r.numer() != 0) {
                    bail!("inconsistent equation: {line}");
                }
                break;
            };
            if let Some((pivot, pivot_rhs)) = &pivots[lead] {
                sub_scaled(&row, coeff, pivot, &mut scratch);
                swap(&mut row, &mut scratch);
                rhs = [rhs[0] - coeff * pivot_rhs[0], rhs[1] - coeff * pivot_rhs[1]];
            } else {
                let inv = coeff.recip();
                for (_, c) in &mut row {
                    *c *= inv;
                }
                pivots[lead] = Some((row, rhs.map(|r| r * inv)));
                break;
            }
        }
    }

    // A row leading with index 0 contains nothing else, so it reads `TARGET = rhs`.
    let Some(Some((_, [x, y]))) = pivots.first() else {
        bail!("position of {TARGET} is not uniquely determined")
    };
    if !x.is_integer() || !y.is_integer() {
        bail!("non-integer coordinates: {TARGET}");
    }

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
    terms
        .into_iter()
        .filter(|&(_, c)| c != 0)
        .map(|(i, c)| (i, Rational64::from(c)))
        .collect()
}

/// Sets `out` to `row - scale * other`, dropping zero terms. Both rows must be sorted by name index.
fn sub_scaled(
    row: &[(usize, Rational64)],
    scale: Rational64,
    other: &[(usize, Rational64)],
    out: &mut Row,
) {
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
            Ordering::Less => *lhs.next().unwrap(),
            Ordering::Greater => {
                let &(idx, coeff) = rhs.next().unwrap();
                (idx, -scale * coeff)
            }
            Ordering::Equal => {
                let &(idx, coeff) = lhs.next().unwrap();
                let &(_, other_coeff) = rhs.next().unwrap();
                (idx, coeff - scale * other_coeff)
            }
        };
        if *term.1.numer() != 0 {
            out.push(term);
        }
    }
}
