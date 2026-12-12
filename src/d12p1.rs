//! We assume every doorway lies in the middle of its wall, so a mundane room is essentially just its four doors
//! and the distances between them. A step out of a door always lands on the facing door of the neighboring room.
//!
//! Call a room deployed with some number of levels of templates a "block". In the input, blocks act the same way.
//! The other doors along a block's edge lead nowhere, so a block is also just four doors in the middle of its walls.
//! Each level is computed by finding the shortest paths between a block's doors through the rooms of its template.
//!
//! The workshop is a block of room `T` with nine levels (the starting map plus eight expansions).
//! The only useful doors on its far left and right are its west and east doors.

use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::fmt::Display;
use std::iter::chain;

const EXPANSIONS: usize = 8;

const N: usize = 0;
const E: usize = 1;
const S: usize = 2;
const W: usize = 3;

const INF: u64 = u64::MAX;

/// `doors[a][b]` is the distance from door `a` to door `b` inside a room.
type Doors = [[u64; 4]; 4];

const WALL: Doors = [[INF; 4]; 4];
const FLOOR: Doors = [[0; 4]; 4];

pub fn solve(input: &str) -> impl Display {
    let rooms: Vec<_> = input
        .split("Room \"")
        .skip(1)
        .map(|section| {
            let rows: Vec<_> = section[3..].split_ascii_whitespace().collect();
            let (template, mundane) = rows.split_at(rows[0].len());
            (section.as_bytes()[0], template.concat(), mundane.concat())
        })
        .collect();

    let mut ids = [0; 256];
    for (i, room) in rooms.iter().enumerate() {
        ids[usize::from(room.0)] = i;
    }
    let index = |name| ids[usize::from(name)];

    let templates: Vec<Vec<_>> = rooms
        .iter()
        .map(|(_, template, _)| template.bytes().map(index).collect())
        .collect();

    let mut doors: Vec<_> = rooms
        .iter()
        .map(|(_, _, mundane)| {
            let cells: Vec<_> = mundane.bytes().map(|b| usize::from(b == b'.')).collect();
            block_doors(&cells, &[WALL, FLOOR])
        })
        .collect();

    for _ in 0..=EXPANSIONS {
        doors = templates
            .iter()
            .map(|template| block_doors(template, &doors))
            .collect();
    }

    doors[index(b'T')][W][E]
}

/// Returns the distances between the four doors of a block made of a square `grid` of rooms,
/// where `doors[grid[i]]` describes room `i`.
fn block_doors(grid: &[usize], doors: &[Doors]) -> Doors {
    let n = grid.len().isqrt();
    let mid = n / 2;
    let node = |row, col, door| 4 * (row * n + col) + door;

    // Each door of the block is the door on the same side of the room in the middle of that side.
    let ends = [
        node(0, mid, N),
        node(mid, n - 1, E),
        node(n - 1, mid, S),
        node(mid, 0, W),
    ];

    // Distances are symmetric, so searching from three of the doors covers every pair.
    let mut block = [[0; 4]; 4];
    for (a, &start) in ends.iter().enumerate().take(3) {
        let dist = search(grid, doors, start);
        for (b, &end) in ends.iter().enumerate() {
            block[a][b] = dist[end];
            block[b][a] = dist[end];
        }
    }
    block
}

/// Returns the distance from `start` to every node in a square `grid` of rooms,
/// where node `4 * i + d` is door `d` of room `i`.
fn search(grid: &[usize], doors: &[Doors], start: usize) -> Vec<u64> {
    let n = grid.len().isqrt();
    let mut dist = vec![INF; 4 * grid.len()];
    let mut queue = BinaryHeap::from([Reverse((0, start))]);
    dist[start] = 0;

    while let Some(Reverse((d, node))) = queue.pop() {
        if d > dist[node] {
            continue;
        }
        let (room, door) = (node / 4, node % 4);

        // Walk to another door of the same room...
        let inside = doors[grid[room]][door]
            .iter()
            .enumerate()
            .map(|(other, &len)| (4 * room + other, len));

        // ...or step through this door onto the facing door (2 sides away) of the next room
        let (row, col) = (room / n, room % n);
        let next = match door {
            N => (row > 0).then(|| room - n),
            E => (col + 1 < n).then(|| room + 1),
            S => (row + 1 < n).then(|| room + n),
            _ => (col > 0).then(|| room - 1),
        };
        let through = next.map(|next| (4 * next + (door ^ 2), 1));

        for (to, len) in chain(inside, through) {
            let d = d.saturating_add(len);
            if d < dist[to] {
                dist[to] = d;
                queue.push(Reverse((d, to)));
            }
        }
    }

    dist
}
