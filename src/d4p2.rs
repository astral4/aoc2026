use std::fmt::Display;

const SKIP: u8 = u8::MAX;
const CODE: [u8; 256] = {
    let mut t = [SKIP; 256];
    t[b'r' as usize] = 1;
    t[b'o' as usize] = 2;
    t[b'y' as usize] = 4;
    t[b'g' as usize] = 8;
    t[b'b' as usize] = 16;
    t[b'v' as usize] = 32;
    t[b'?' as usize] = 0;
    t
};

pub fn solve(input: &str) -> impl Display {
    let mut s: Vec<_> = input.bytes().map(|b| CODE[usize::from(b)]).collect();
    s.retain(|&c| c != SKIP);
    let n = s.len();

    (1..n)
        .find(|&p| {
            (0..p).all(|i| {
                let mut seen = 0;
                s[i..].iter().step_by(p).all(|&c| {
                    seen |= c;
                    seen & seen.wrapping_sub(1) == 0 // at most one letter so far
                })
            })
        })
        .unwrap_or(n)
}
