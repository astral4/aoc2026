use std::fmt::Display;

pub fn solve(input: &str) -> impl Display {
    regions(input.as_bytes())
        .into_iter()
        .map(solve_region)
        .product::<u64>()
}

fn regions(input: &[u8]) -> Vec<&[u8]> {
    let mut out = Vec::new();
    let mut start = None;
    let mut pos = 0;
    for line in input.split_inclusive(|&b| b == b'\n') {
        let blank = line.iter().all(u8::is_ascii_whitespace);
        match (blank, start) {
            (false, None) => start = Some(pos),
            (true, Some(s)) => {
                out.push(&input[s..pos]);
                start = None;
            }
            _ => {}
        }
        pos += line.len();
    }
    if let Some(s) = start {
        out.push(&input[s..]);
    }
    out
}

fn solve_region(g: &[u8]) -> u64 {
    let stride = g
        .iter()
        .position(|&b| b == b'\n')
        .map_or(g.len(), |p| p + 1);
    let steps = [1, stride, 1usize.wrapping_neg(), stride.wrapping_neg()];

    let mut total = 0;
    // (tile, came from, distance)
    let mut stack = Vec::new();
    for (robot, _) in g.iter().enumerate().filter(|&(_, &b)| b == b'@') {
        stack.clear();
        stack.push((robot, usize::MAX, 0u64));
        total += loop {
            let (v, from, d) = stack.pop().expect("a robot cannot reach any shelter");
            if g[v] == b'S' {
                break d;
            }
            for s in steps {
                let u = v.wrapping_add(s);
                if u != from && matches!(g.get(u), Some(b'.' | b'S' | b'@')) {
                    stack.push((u, v, d + 1));
                }
            }
        };
    }
    total
}
