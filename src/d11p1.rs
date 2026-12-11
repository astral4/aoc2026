use std::fmt::Display;

const START: i64 = 2026;

pub fn solve(input: &str) -> impl Display {
    input.lines().fold(START, |acc, line| step(line, acc))
}

fn step(line: &str, acc: i64) -> i64 {
    let rest = line
        .strip_prefix("acc = ")
        .expect("line must start with `acc = `");

    let instr = match rest.split_once(" if acc ") {
        Some((instr, cond)) => {
            let (op, y) = cond.split_once(' ').expect("bad condition");
            let y = y.parse().expect("bad Y");
            let take = match op {
                "<" => acc < y,
                ">" => acc > y,
                _ => panic!("unknown comparison {op:?}"),
            };
            if !take {
                return acc;
            }
            instr
        }
        None => rest,
    };

    if let Some(x) = instr.strip_prefix("acc + ") {
        acc + x.parse::<i64>().expect("bad X")
    } else if let Some(x) = instr.strip_suffix(" - acc") {
        x.parse::<i64>().expect("bad X") - acc
    } else {
        panic!("unknown instruction")
    }
}
