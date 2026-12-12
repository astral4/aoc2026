//! We assume every doorway lies in the middle of its wall, so a mundane room is essentially just its four doors
//! and the distances between them. A step out of a door always lands on the facing door of the neighboring room.
//!
//! Call a room deployed with some number of levels of templates a "block". In the input, blocks act the same way.
//! The other doors along a block's edge lead nowhere, so a block is also just four doors in the middle of its walls.
//! Each level is computed by finding the shortest paths between a block's doors through the rooms of its template.
//!
//! Call a door of a room "live" if it connects to any other door of that room. In the input, all live doors connect to each other,
//! and the set of live doors is the same at every level. If we join neighboring rooms of a template
//! whenever both facing doors are live (and join neighboring floor cells of a mundane room), we get a tree.
//! So, there is only one path between two doors of a block; i.e. the shortest path is the only path.
//! We can first trace each path, then compute the distance at each level as a sum of distances at the level below.
//!
//! The workshop is a block of room `T` with nine levels (the starting map plus eight expansions).
//! The only useful doors on its far left and right are its west and east doors.

use std::fmt::Display;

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

/// The path between two doors of a block.
struct Route {
    /// The number of steps taken between rooms.
    steps: u64,
    /// For each room, `(room, entry door, exit door)`.
    legs: Vec<(usize, usize, usize)>,
}

/// `routes[a][b]` is the path from door `a` to door `b` of a block (if one exists).
type Routes = [[Option<Route>; 4]; 4];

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
    let index = |name: u8| ids[usize::from(name)];

    let mut doors: Vec<_> = rooms
        .iter()
        .map(|(_, _, mundane)| {
            let cells: Vec<_> = mundane.bytes().map(|b| usize::from(b == b'.')).collect();
            measure(&block_routes(&cells, &[WALL, FLOOR]), &[WALL, FLOOR])
        })
        .collect();

    let routes: Vec<_> = rooms
        .iter()
        .map(|(_, template, _)| {
            let grid: Vec<_> = template.bytes().map(index).collect();
            block_routes(&grid, &doors)
        })
        .collect();

    for _ in 0..=EXPANSIONS {
        doors = routes.iter().map(|block| measure(block, &doors)).collect();
    }

    doors[index(b'T')][W][E]
}

/// Returns the distances between the four doors of a block with paths `routes`,
/// where `doors[room]` describes each room crossed by the paths.
fn measure(routes: &Routes, doors: &[Doors]) -> Doors {
    routes.each_ref().map(|row| {
        row.each_ref().map(|route| {
            route.as_ref().map_or(INF, |route| {
                let legs: u64 = route
                    .legs
                    .iter()
                    .map(|&(room, entry, exit)| doors[room][entry][exit])
                    .sum();
                route.steps + legs
            })
        })
    })
}

/// Returns the paths between the four doors of a block made of a square `grid` of rooms,
/// where `doors[grid[i]]` describes room `i`.
fn block_routes(grid: &[usize], doors: &[Doors]) -> Routes {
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
    ends.map(|start| {
        let parent = trace(grid, doors, start);
        ends.map(|end| {
            let mut route = Route {
                steps: 0,
                legs: Vec::new(),
            };
            let mut node = end;
            while node != start {
                let prev = parent[node]?;
                if prev / 4 == node / 4 {
                    route.legs.push((grid[node / 4], prev % 4, node % 4));
                } else {
                    route.steps += 1;
                }
                node = prev;
            }
            Some(route)
        })
    })
}

/// Walks the tree of rooms in a square `grid` out from `start`,
/// where `doors[grid[i]]` describes room `i` and node `4 * i + d` is door `d` of room `i`.
/// Returns the node that each node was reached from, or `None` for nodes that weren't reached.
fn trace(grid: &[usize], doors: &[Doors], start: usize) -> Vec<Option<usize>> {
    let n = grid.len().isqrt();
    let mut parent = vec![None; 4 * grid.len()];
    let mut stack = vec![start];
    parent[start] = Some(start);

    while let Some(node) = stack.pop() {
        let (room, door) = (node / 4, node % 4);
        let (row, col) = (room / n, room % n);

        // Cross to another door of the room...
        for (other, &len) in doors[grid[room]][door].iter().enumerate() {
            if other == door || len == INF {
                continue;
            }
            let exit = 4 * room + other;
            parent[exit] = Some(node);

            // ...then step through it onto the facing door (2 sides away) of the next room
            let next = match other {
                N => (row > 0).then(|| room - n),
                E => (col + 1 < n).then(|| room + 1),
                S => (row + 1 < n).then(|| room + n),
                _ => (col > 0).then(|| room - 1),
            };
            if let Some(next) = next {
                let entry = 4 * next + (other ^ 2);
                parent[entry] = Some(exit);
                stack.push(entry);
            }
        }
    }

    parent
}
