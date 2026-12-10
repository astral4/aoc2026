use anyhow::Result;
use hashbrown::HashMap;
use std::io::{Read, read_to_string};

type Point = (i64, i64);

const TARGET: &str = "SHOVEL";

pub fn solve(reader: impl Read) -> Result<()> {
    let input = read_to_string(reader)?;

    let mut map = HashMap::with_capacity(input.lines().count());
    map.extend(input.lines().map(|line| {
        let (name, rest) = line.split_once(' ').unwrap();
        (name, Slot::Raw(rest))
    }));

    let (x, y) = locate(&mut map, TARGET);

    println!("{x},{y}");
    Ok(())
}

#[derive(Clone, Copy)]
enum Slot<'a> {
    /// Not yet looked at.
    Raw(&'a str),
    /// Resolved.
    Done(Point),
}

enum Def<'a> {
    At(Point),
    Offset(&'a str, Point),
    Between(&'a str, &'a str),
}

/// Resolves `name`.
fn locate<'a>(map: &mut HashMap<&'a str, Slot<'a>>, name: &'a str) -> Point {
    let rest = match map[name] {
        Slot::Raw(rest) => rest,
        Slot::Done(p) => return p,
    };
    let p = match parse(rest) {
        Def::At(p) => p,
        Def::Offset(base, (dx, dy)) => {
            let (x, y) = locate(map, base);
            (x + dx, y + dy)
        }
        Def::Between(a, b) => {
            let (ax, ay) = locate(map, a);
            let (bx, by) = locate(map, b);
            (ax.midpoint(bx), ay.midpoint(by))
        }
    };
    map.insert(name, Slot::Done(p));
    p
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
