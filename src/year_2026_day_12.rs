use std::cmp::Reverse;
use std::collections::BinaryHeap;

const LEFT: usize = 0;
const RIGHT: usize = 1;
const TOP: usize = 2;
const BOTTOM: usize = 3;
const DIRECTIONS: [usize; 4] = [LEFT, RIGHT, TOP, BOTTOM];

type Door = ((usize, usize), usize);
type RoomCosts = [[u64; 4]; 4];
type LevelCosts = [RoomCosts; 128];

fn door_positions(size: usize) -> [(usize, usize); 4] {
    let middle = size / 2;
    [
        (0       , middle  ),
        (size - 1, middle  ),
        (middle  , 0       ),
        (middle  , size - 1),
    ]
}

fn neighbor((x, y): (usize, usize), direction: usize, size: usize) -> Option<Door> {
    match direction {
        LEFT   if x > 0        => Some(((x - 1, y), RIGHT)),
        RIGHT  if x + 1 < size => Some(((x + 1, y), LEFT)),
        TOP    if y > 0        => Some(((x, y - 1), BOTTOM)),
        BOTTOM if y + 1 < size => Some(((x, y + 1), TOP)),
        _ => None,
    }
}

fn bfs(start: (usize, usize), end: (usize, usize), map: &[&[u8]]) -> u64 {
    let size = map.len();
    let mut visited = vec![false; size * size];
    visited[start.1 * size + start.0] = true;

    let mut queue = vec![(start, 0)];
    let mut id = 0;
    while id < queue.len() {
        let (position, cost) = queue[id];
        id += 1;
        if position == end {
            return cost;
        }

        for direction in DIRECTIONS {
            let Some(((x, y), _)) = neighbor(position, direction, size) else {
                continue;
            };
            let index = y * size + x;
            if !visited[index] && map[y][x] != b'#' {
                visited[index] = true;
                queue.push(((x, y), cost + 1));
            }
        }
    }

    u64::MAX
}

fn dijkstra(from: usize, targets: &[usize], map: &[&[u8]], level_costs: &LevelCosts) -> [u64; 4] {
    let size = map.len();
    let doors = door_positions(size);
    let start = (doors[from], from);
    let mut heap = BinaryHeap::from([(Reverse(0), start)]);
    let mut distances = vec![[u64::MAX; 4]; size * size];
    let (x, y) = doors[from];
    distances[y * size + x][from] = 0;
    let mut remaining = targets.len();

    while let Some((Reverse(score), (position, direction))) = heap.pop() {
        let (x, y) = position;
        if score > distances[y * size + x][direction] {
            continue;
        }

        if position == doors[direction] && (position, direction) != start {
            remaining -= 1;
            if remaining == 0 {
                break;
            }

            continue;
        }

        let mut relax = |next: Door, new_score: u64| {
            let ((nx, ny), dir) = next;
            let best = &mut distances[ny * size + nx][dir];
            if new_score < *best {
                *best = new_score;
                heap.push((Reverse(new_score), next));
            }
        };

        let costs = &level_costs[map[y][x] as usize];
        for exit in DIRECTIONS {
            if exit == direction {
                continue;
            }

            let cost = costs[direction][exit];
            if cost == u64::MAX {
                continue;
            }

            let exit_score = score + cost;
            if let Some(next) = neighbor(position, exit, size) {
                relax(next, exit_score + 1);
            } else if position == doors[exit] && targets.contains(&exit) {
                relax((position, exit), exit_score);
            }
        }
    }

    DIRECTIONS.map(|to| {
        let (x, y) = doors[to];
        distances[y * size + x][to]
    })
}

fn mundane_costs(map: &[&[u8]]) -> RoomCosts {
    let doors = door_positions(map.len());
    let mut costs = [[u64::MAX; 4]; 4];

    for from in DIRECTIONS {
        for to in DIRECTIONS {
            costs[from][to] = bfs(doors[from], doors[to], map);
        }
    }

    costs
}

fn recursive_costs(map: &[&[u8]], level_costs: &LevelCosts) -> RoomCosts {
    let mut costs = [[0; 4]; 4];

    for from in 0..3 {
        let targets = &DIRECTIONS[from + 1..];
        let distances = dijkstra(from, targets, map, level_costs);

        for &to in targets {
            costs[from][to] = distances[to];
            costs[to][from] = distances[to];
        }
    }

    costs
}

pub fn run(input: &str) -> (u64, Option<u64>) {
    let mut rooms = Vec::new();
    let mut costs = [[[u64::MAX; 4]; 4]; 128];

    for room in input.split("\n\n\n") {
        let (header, maps) = room.split_once("\n\n").unwrap();
        let (recursive, mundane) = maps.split_once("\n\n").unwrap();

        let name = header.as_bytes()[6] as usize;
        let recursive: Vec<_> = recursive.lines().map(str::as_bytes).collect();
        let mundane: Vec<_> = mundane.lines().map(str::as_bytes).collect();

        costs[name] = mundane_costs(&mundane);
        rooms.push((name, recursive));
    }

    for _ in 0..8 {
        let mut next = [[[u64::MAX; 4]; 4]; 128];
        for (name, recursive) in &rooms {
            next[*name] = recursive_costs(recursive, &costs);
        }
        costs = next;
    }

    let (_, workshop) = rooms
        .iter()
        .find(|(name, _)| *name == b'T' as usize)
        .unwrap();

    let part1 = dijkstra(LEFT, &[RIGHT], workshop, &costs)[RIGHT];

    (part1, None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils;

    #[test]
    fn test_part1() {
        let (part1, _) = run(r#"Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##
"#);
        assert_eq!(part1, 19472200);
    }

    #[test]
    fn test_real() {
        let input = utils::read_input(2026, 12);
        let (part1, _) = run(&input);

        assert_eq!(part1, 919011602693118);
    }
}
