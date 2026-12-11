use std::fmt::Display;

const START: i64 = 2026;

pub fn solve(input: &str) -> impl Display {
    let bytes = input.as_bytes();
    let mut acc = START;
    let mut i = 0;
    while i < bytes.len() {
        i += "acc = ".len();
        let next = if bytes[i] == b'a' {
            i += "acc + ".len();
            acc + parse_int(bytes, &mut i)
        } else {
            let x = parse_int(bytes, &mut i);
            i += " - acc".len();
            x - acc
        };

        let take = if bytes.get(i) == Some(&b' ') {
            i += " if acc ".len();
            let less = bytes[i] == b'<';
            i += "< ".len();
            let y = parse_int(bytes, &mut i);
            if less { acc < y } else { acc > y }
        } else {
            true
        };

        i += 1; // newline

        if take {
            acc = next;
        }
    }
    acc
}

/// Parses an integer starting at `bytes[*i]` and advances `*i` past it.
fn parse_int(bytes: &[u8], i: &mut usize) -> i64 {
    let neg = bytes[*i] == b'-';
    *i += usize::from(neg);

    let mut n = 0;
    while let Some(&b) = bytes.get(*i)
        && b.is_ascii_digit()
    {
        n = n * 10 + i64::from(b - b'0');
        *i += 1;
    }
    if neg { -n } else { n }
}
