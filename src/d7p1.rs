use anyhow::{Result, anyhow, bail};
use hashbrown::HashMap;
use std::io::{BufRead, read_to_string};

type Point = (i64, i64);

const TARGET: &str = "SHOVEL";

pub fn solve(reader: impl BufRead) -> Result<()> {
    let input = read_to_string(reader)?;
    let mut map = HashMap::new();
    for line in input.lines() {
        if let Some((name, rest)) = line.trim().split_once(' ') {
            map.insert(name, Slot::Raw(rest));
        }
    }

    let mut stack = vec![TARGET];
    while let Some(&name) = stack.last() {
        let def = match *map
            .get(name)
            .ok_or_else(|| anyhow!("undefined name: {name}"))?
        {
            Slot::Done(_) => {
                stack.pop();
                continue;
            }
            Slot::Pending(d) => d,
            Slot::Raw(rest) => parse(rest).ok_or_else(|| anyhow!("malformed name: {name}"))?,
        };

        let value = match def {
            Def::At(p) => Some(p),
            Def::Offset(base, (dx, dy)) => {
                if let Some((x, y)) = need(&map, base)? {
                    Some((x + dx, y + dy))
                } else {
                    stack.push(base);
                    None
                }
            }
            Def::Between(a, b) => match (need(&map, a)?, need(&map, b)?) {
                (Some(p), Some(q)) => {
                    Some(midpoint(p, q).ok_or_else(|| anyhow!("non-integer coordinates: {name}"))?)
                }
                (None, _) => {
                    stack.push(a);
                    None
                }
                (_, None) => {
                    stack.push(b);
                    None
                }
            },
        };

        match value {
            Some(p) => {
                map.insert(name, Slot::Done(p));
                stack.pop();
            }
            None => {
                map.insert(name, Slot::Pending(def));
            }
        }
    }

    let Some(&Slot::Done((x, y))) = map.get(TARGET) else {
        bail!("undefined name: {TARGET}")
    };

    println!("{x},{y}");
    Ok(())
}

#[derive(Clone, Copy)]
enum Slot<'a> {
    /// Not yet looked at.
    Raw(&'a str),
    /// On the stack; waiting for a dependency.
    Pending(Def<'a>),
    /// Resolved.
    Done(Point),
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

/// Ok(Some(p)) = resolved; Ok(None) = must be pushed; Err(_) = cycle/undefined.
fn need(map: &HashMap<&str, Slot>, name: &str) -> Result<Option<Point>> {
    match map.get(name) {
        Some(Slot::Done(p)) => Ok(Some(*p)),
        Some(Slot::Raw(_)) => Ok(None),
        Some(Slot::Pending(_)) => bail!("cycle detected: {name}"),
        None => bail!("undefined name: {name}"),
    }
}

fn midpoint((ax, ay): Point, (bx, by): Point) -> Option<Point> {
    let (sx, sy) = (ax + bx, ay + by);
    (sx % 2 == 0 && sy % 2 == 0).then_some((sx / 2, sy / 2))
}
