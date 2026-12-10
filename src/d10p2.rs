use hashbrown::HashMap;
use std::array::from_fn as array_from_fn;
use std::fmt::Display;
use std::iter::zip;

/// Robots per heuristic table.
const GROUP_SIZE: usize = 2;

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

    let mazes: Vec<_> = region
        .iter()
        .enumerate()
        .filter(|&(_, &b)| b == b'@')
        .map(|(robot, _)| Maze::explore(region, robot, steps))
        .collect();

    if mazes.len() <= GROUP_SIZE {
        // This value should be `GROUP_SIZE - 1` but generic_const_exprs is unstable
        search::<1>(&mazes)
    } else {
        search::<GROUP_SIZE>(&mazes)
    }
}

struct Maze {
    next: Vec<[u16; 4]>,
    goal: u16,
}

impl Maze {
    fn explore(region: &[u8], robot: usize, steps: [usize; 4]) -> Self {
        let mut next = vec![[0; 4]];
        let mut goal = 0;
        let mut stack = vec![(robot, usize::MAX, 0)];
        while let Some((v, from, id)) = stack.pop() {
            if region[v] == b'S' {
                goal = id;
            }
            for (d, s) in steps.into_iter().enumerate() {
                let u = v.wrapping_add(s);
                if u != from && matches!(region.get(u), Some(b'.' | b'S' | b'@')) {
                    let uid = u16::try_from(next.len()).expect("area too large for u16 tile IDs");
                    let mut n = [uid; 4];
                    n[d ^ 2] = id;
                    next.push(n);
                    next[usize::from(id)][d] = uid;
                    stack.push((u, v, uid));
                }
            }
        }

        Self { next, goal }
    }

    fn len(&self) -> usize {
        self.next.len()
    }
}

fn search<const R: usize>(mazes: &[Maze]) -> u64 {
    let k = mazes.len();
    // Heuristic tables over groups of `R` robots. Heuristic: the exact number of instructions needed by a group of robots.
    let tables: Vec<_> = combinations(k, R)
        .into_iter()
        .map(|group| GroupTable::<R>::new(mazes, group.try_into().unwrap()))
        .collect();
    let heuristic = |pos: &[_]| tables.iter().map(|t| t.get(pos)).max().unwrap_or(0);

    // Pack state into one u64 (one digit per robot)
    let mut place = Vec::with_capacity(k);
    let mut size = 1u64;
    for m in mazes {
        place.push(size);
        size = size
            .checked_mul(m.len() as u64)
            .expect("too many robot positions to pack into a u64");
    }
    let goal: u64 = zip(mazes, &place)
        .map(|(m, &pl)| u64::from(m.goal) * pl)
        .sum();
    let h0 = heuristic(&vec![0; k]) as usize;

    // LIFO priority within each bucket favors the deepest states and reaches the goal sooner.
    let mut buckets = vec![Vec::new(); h0 + 1];
    let mut best = Best::new(size, R == 1);
    buckets[h0].push((0, 0));
    best.improve(0, 0);

    let mut pos = vec![0; k];
    let mut next = vec![0; k];
    let mut f = h0;
    while f < buckets.len() {
        while let Some((code, dist)) = buckets[f].pop() {
            if code == goal {
                return u64::from(dist);
            }

            let mut rest = code;
            #[expect(clippy::cast_possible_truncation)]
            for (p, m) in zip(&mut pos, mazes) {
                *p = (rest % m.len() as u64) as u16;
                rest /= m.len() as u64;
            }

            for d in 0..4 {
                let mut next_code = 0;
                for (((n, &p), m), &pl) in zip(&mut next, &pos).zip(mazes).zip(&place) {
                    *n = m.next[p as usize][d];
                    next_code += u64::from(*n) * pl;
                }
                let next_dist = dist + 1;
                if !best.improve(next_code, next_dist) {
                    continue;
                }
                let h = heuristic(&next);
                if h == u16::MAX {
                    // Some group can never finish together from here
                    continue;
                }
                let nf = next_dist as usize + h as usize;
                if nf >= buckets.len() {
                    buckets.resize(nf + 1, Vec::new());
                }
                buckets[nf].push((next_code, next_dist));
            }
        }
        f += 1;
    }

    panic!("no instruction sequence works")
}

/// All `r`-element subsets of `0..k` as sorted index lists.
fn combinations(k: usize, r: usize) -> Vec<Vec<usize>> {
    if r == 0 {
        return vec![Vec::new()];
    }
    (r - 1..k)
        .flat_map(|last| {
            combinations(last, r - 1).into_iter().map(move |mut c| {
                c.push(last);
                c
            })
        })
        .collect()
}

/// The fewest instructions needed for a group of robots for every joint position of the group.
struct GroupTable<const R: usize> {
    /// (robot, place value of its digit in the table index)
    digits: [(usize, usize); R],
    dist: Vec<u16>,
}

impl<const R: usize> GroupTable<R> {
    fn new(mazes: &[Maze], group: [usize; R]) -> Self {
        let mut place = [0; R];
        let mut size = 1;
        for (p, &i) in zip(&mut place, &group) {
            *p = size;
            size *= mazes[i].len();
        }

        let index = |tiles| -> usize { zip(tiles, place).map(|(t, p)| t as usize * p).sum() };

        let mut dist = vec![u16::MAX; size];
        let goal = group.map(|i| mazes[i].goal);
        dist[index(goal)] = 0;

        // Each robot was either on the neighbor behind or here already if blocked.
        // moved = clear bit r; stayed = set bit r
        let picks_with = |r, bit| {
            (0..1 << R)
                .filter(|p| p >> r & 1 == bit)
                .fold(0, |set, p| set | 1 << p)
        };
        let moved_picks: [_; R] = array_from_fn(|r| picks_with(r, 0));
        let stayed_picks: [_; R] = array_from_fn(|r| picks_with(r, 1));

        let mut queue = Vec::with_capacity(size);
        queue.push(goal);
        let mut head = 0;
        while let Some(&tiles) = queue.get(head) {
            head += 1;
            let next_dist = dist[index(tiles)] + 1;
            let moves: [_; R] = array_from_fn(|r| mazes[group[r]].next[tiles[r] as usize]);
            for d in 0..4 {
                let mut possible_picks = u32::MAX;
                for r in 0..R {
                    let t = tiles[r];
                    let m = moves[r];
                    let moved_here = if m[d ^ 2] == t { 0 } else { moved_picks[r] };
                    let stayed_here = if m[d] == t { stayed_picks[r] } else { 0 };
                    possible_picks &= moved_here | stayed_here;
                }
                while possible_picks != 0 {
                    let pick = possible_picks.trailing_zeros();
                    possible_picks &= possible_picks - 1;
                    let prev = array_from_fn(|r| {
                        if pick >> r & 1 == 0 {
                            moves[r][d ^ 2]
                        } else {
                            tiles[r]
                        }
                    });
                    let i = index(prev);
                    if dist[i] == u16::MAX {
                        dist[i] = next_dist;
                        queue.push(prev);
                    }
                }
            }
        }

        Self {
            digits: array_from_fn(|r| (group[r], place[r])),
            dist,
        }
    }

    fn get(&self, pos: &[u16]) -> u16 {
        let i: usize = self
            .digits
            .iter()
            .map(|&(i, place)| pos[i] as usize * place)
            .sum();
        self.dist[i]
    }
}

/// The fewest instructions found so far for each state. States are stored as their complement, so larger is better.
enum Best {
    Dense(Vec<u16>),
    Sparse(HashMap<u64, u16>),
}

impl Best {
    /// `dense` = whether the search is expected to reach a large share of the `size` packed states.
    fn new(size: u64, dense: bool) -> Self {
        const DENSE_LIMIT: u64 = 1 << 26;

        if dense && size <= DENSE_LIMIT {
            Best::Dense(vec![0; usize::try_from(size).unwrap()])
        } else {
            Best::Sparse(HashMap::new())
        }
    }

    /// Records `dist` for `code` unless it was already reached at least as cheaply. Returns whether it was recorded.
    fn improve(&mut self, code: u64, dist: u16) -> bool {
        #[expect(clippy::cast_possible_truncation)]
        let slot = match self {
            Best::Dense(v) => &mut v[code as usize],
            Best::Sparse(m) => m.entry(code).or_default(),
        };
        let better = !dist > *slot;
        if better {
            *slot = !dist;
        }
        better
    }
}
