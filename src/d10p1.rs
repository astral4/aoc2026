use std::fmt::Display;

pub fn solve(input: &str) -> impl Display {
    input
        .split("\n\n")
        .map(str::as_bytes)
        .map(solve_region)
        .product::<u64>()
}

fn solve_region(region: &[u8]) -> u64 {
    let stride = region
        .iter()
        .position(|&b| b == b'\n')
        .map_or(region.len(), |p| p + 1);
    let steps = [1, stride, 1usize.wrapping_neg(), stride.wrapping_neg()];

    let mut total = 0;
    // (tile, came from, distance)
    let mut stack = Vec::new();
    for (robot, _) in region.iter().enumerate().filter(|&(_, &b)| b == b'@') {
        stack.clear();
        stack.push((robot, usize::MAX, 0u64));
        total += loop {
            let (v, from, d) = stack.pop().expect("a robot cannot reach any shelter");
            if region[v] == b'S' {
                break d;
            }
            for s in steps {
                let u = v.wrapping_add(s);
                if u != from && matches!(region.get(u), Some(b'.' | b'S' | b'@')) {
                    stack.push((u, v, d + 1));
                }
            }
        };
    }
    total
}
