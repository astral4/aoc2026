use anyhow::Result;
use std::io::{Read, read_to_string};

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

pub fn solve(reader: impl Read) -> Result<()> {
    let mut s = read_to_string(reader)?.into_bytes();
    let mut n = 0;
    for i in 0..s.len() {
        let code = CODE[usize::from(s[i])];
        s[n] = code;
        n += usize::from(code != SKIP);
    }
    s.truncate(n);

    let answer = (1..=n)
        .find(|&p| {
            (0..p).all(|i| {
                let mut seen = 0;
                s[i..].iter().step_by(p).all(|&c| {
                    seen |= c;
                    seen & seen.wrapping_sub(1) == 0 // at most one letter so far
                })
            })
        })
        .expect("p = n always works");

    println!("{answer}");
    Ok(())
}
