use std::fmt::Display;

const BIT: [u8; 256] = {
    let mut t = [0; 256];
    t[b'r' as usize] = 1;
    t[b'o' as usize] = 2;
    t[b'y' as usize] = 4;
    t[b'g' as usize] = 8;
    t[b'b' as usize] = 16;
    t[b'v' as usize] = 32;
    t
};

pub fn solve(input: &str) -> impl Display {
    let mut total = 0;
    // The lines are short, so splitting bytes directly is faster than `str::lines`.
    for s in input.as_bytes().split(|&b| b == b'\n') {
        let period = (1..s.len())
            .find(|&p| {
                (0..p).all(|i| {
                    let mut seen = 0;
                    s[i..].iter().step_by(p).all(|&c| {
                        seen |= BIT[usize::from(c)];
                        seen & seen.wrapping_sub(1) == 0 // at most one letter so far
                    })
                })
            })
            .unwrap_or(s.len());
        total += period;
    }

    total
}
