use std::cmp::Reverse;
use std::fmt::Display;

pub fn solve(input: &str) -> impl Display {
    let mut counts = [0u32; 1000];
    for line in input.lines() {
        counts[line.parse::<usize>().unwrap()] += 1;
    }

    let mut values: Vec<usize> = (0..counts.len()).filter(|&v| counts[v] > 0).collect();
    values.sort_by_key(|&v| Reverse(counts[v]));
    values[..3].iter().product::<usize>()
}
