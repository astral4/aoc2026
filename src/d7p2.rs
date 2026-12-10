use hashbrown::HashMap;
use std::array::from_fn as array_from_fn;
use std::fmt::Display;

type Point = (i64, i64);
/// A sparse linear combination of names sorted by name index.
type Row = Vec<(usize, i64)>;
/// A row with its right-hand side.
type Pivot = (Row, [i64; 2]);

const TARGET: &str = "X";

pub fn solve(input: &str) -> impl Display {
    // Counting newline bytes is faster than `str::lines().count()`.
    let mut ids = HashMap::with_capacity(input.bytes().filter(|&b| b == b'\n').count());
    ids.insert(TARGET, 0);

    let mut id = |name| {
        let next = ids.len();
        *ids.entry(name).or_insert(next)
    };

    // pivots[i] = the reduced row whose highest-index name is i (if any).
    let mut pivots: Vec<Option<Pivot>> = Vec::new();

    for line in input.lines() {
        let (name, rest) = line.split_once(' ').unwrap();
        let this = id(name);
        let (mut row, mut rhs) = match parse(rest) {
            Def::At((x, y)) => (vec![(this, 1)], [x, y]),
            Def::Offset(base, (dx, dy)) => (vec![(this, 1), (id(base), -1)], [dx, dy]),
            Def::Between(left, right) => (vec![(this, 2), (id(left), -1), (id(right), -1)], [0, 0]),
        };
        normalize(&mut row);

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
                break;
            };
            if let Some((pivot, pivot_rhs)) = &pivots[lead] {
                let pivot_coeff = pivot.last().expect("pivot rows are nonempty").1;
                let g = gcd(coeff, pivot_coeff);
                let (p, c) = (pivot_coeff / g, coeff / g);
                for (_, a) in &mut row {
                    *a *= p;
                }
                row.extend(pivot.iter().map(|&(i, b)| (i, -c * b)));
                normalize(&mut row);
                rhs = array_from_fn(|k| p * rhs[k] - c * pivot_rhs[k]);
            } else {
                pivots[lead] = Some((row, rhs));
                break;
            }
        }
    }

    // A row leading with index 0 contains nothing else, so it reads `a * TARGET = rhs`.
    let (row, [x, y]) = pivots[0]
        .as_ref()
        .expect("position is not uniquely determined");
    let a = row[0].1;
    let (x, y) = (x / a, y / a);

    format!("{x},{y}")
}

enum Def<'a> {
    At(Point),
    Offset(&'a str, Point),
    Between(&'a str, &'a str),
}

/// Parses the part of a line after the name.
fn parse(rest: &str) -> Def<'_> {
    let mut words = rest.split_ascii_whitespace().skip(1);
    let mut word = || words.next().unwrap();
    match word() {
        "at" => Def::At(pair(word())),
        "between" => {
            let a = word();
            word(); // "and"
            Def::Between(a, word())
        }
        delta => {
            word(); // "from"
            Def::Offset(word(), pair(delta))
        }
    }
}

fn pair(s: &str) -> Point {
    let (x, y) = s.split_once(',').unwrap();
    (x.parse().unwrap(), y.parse().unwrap())
}

/// Sorts terms by name index, combines repeated names, and drops zero terms.
fn normalize(terms: &mut Row) {
    terms.sort_by_key(|&(i, _)| i);
    terms.dedup_by(|cur, prev| {
        cur.0 == prev.0 && {
            prev.1 += cur.1;
            true
        }
    });
    terms.retain(|&(_, c)| c != 0);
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
