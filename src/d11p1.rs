use std::fmt::Display;

const START: i64 = 2026;

pub fn solve(input: &str) -> impl Display {
    let bytes = input.as_bytes();
    let mut acc = START;
    let mut i = 0;
    while i < bytes.len() {
        i += "acc = ".len();
        let rev_sub = bytes[i] != b'a';
        let x = if rev_sub {
            let x = parse_int(bytes, &mut i);
            i += " - acc".len();
            x
        } else {
            i += "acc + ".len();
            parse_int(bytes, &mut i)
        };

        let take = if bytes.get(i) == Some(&b' ') {
            let less = bytes[i + " if acc ".len()] == b'<';
            i += " if acc < ".len();
            let y = parse_int(bytes, &mut i);
            if less { acc < y } else { acc > y }
        } else {
            true
        };

        i += 1; // newline

        if take {
            acc = if rev_sub { x - acc } else { acc + x };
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
