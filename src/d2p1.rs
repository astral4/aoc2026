use std::fmt::Display;

pub fn solve(input: &str) -> impl Display {
    let mut current = 0;
    let mut total = 0;
    for b in input.trim_end().bytes() {
        let t = color_index(b);
        total += usize::from((t + 5 - current) % 6 + 1);
        current = t;
    }
    total
}

fn color_index(b: u8) -> u8 {
    match b {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => unreachable!("invalid color"),
    }
}
