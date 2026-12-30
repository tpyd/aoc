use std::collections::HashSet;

const DIRECTIONS: [(isize, isize); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

struct Tile {
    distance: u32,
    next: [usize; 4],
}

pub fn run(input: &str) -> (u64, u64) {
    let mut part1 = 1;
    let mut part2 = 1;

    for region in input.split("\n\n") {
        let shelter: Vec<&[u8]> = region.lines().map(str::as_bytes).collect();
        let exit_y = shelter.len() - 2;
        let mut ids = vec![vec![usize::MAX; shelter[0].len()]; shelter.len()];
        let mut mazes = Vec::new();
        let mut starts = Vec::new();

        for (x, &tile) in shelter[exit_y].iter().enumerate() {
            if tile != b'S' {
                continue;
            }

            let mut maze = Vec::new();
            let mut queue = vec![(x, exit_y, 0)];
            ids[exit_y][x] = 0;
            let mut id = 0;
            while id < queue.len() {
                let (x, y, distance) = queue[id];
                if shelter[y][x] == b'@' {
                    starts.push(id);
                }

                let next = DIRECTIONS.map(|(dx, dy)| {
                    let nx = x.wrapping_add_signed(dx);
                    let ny = y.wrapping_add_signed(dy);
                    if shelter[ny][nx] == b'#' {
                        return id;
                    }
                    if ids[ny][nx] == usize::MAX {
                        ids[ny][nx] = queue.len();
                        queue.push((nx, ny, distance + 1));
                    }
                    ids[ny][nx]
                });
                maze.push(Tile { distance, next });
                id += 1;
            }
            mazes.push(maze);
        }

        let max_id = mazes.iter().map(Vec::len).max().unwrap() - 1;
        let bits = (usize::BITS - max_id.leading_zeros()) as usize;
        assert!(bits * mazes.len() <= 64, "robot positions exceed 64 bits");
        let mask = (1u64 << bits) - 1;

        let mut start = 0u64;
        let mut score = 0;
        let mut total = 0;
        for (robot, &id) in starts.iter().enumerate() {
            start |= (id as u64) << (robot * bits);
            let distance = mazes[robot][id].distance;
            total += distance;
            score = score.max(distance);
        }
        part1 *= total as u64;

        let mut buckets = [Vec::new(), Vec::new(), Vec::new()];
        let mut visited = HashSet::new();
        buckets[0].push((0, start));

        let region_distance = loop {
            if buckets[0].is_empty() {
                let advance = buckets.iter().position(|b| !b.is_empty()).unwrap();
                buckets.rotate_left(advance);
                score += advance as u32;
            }
            let (distance, positions) = buckets[0].pop().unwrap();

            if !visited.insert(positions) {
                continue;
            }

            if positions == 0 {
                break distance;
            }

            // Decode each robot once and build all four broadcasts together.
            let mut successors = [(0u64, 0u32); 4];
            for (robot, maze) in mazes.iter().enumerate() {
                let shift = robot * bits;
                let id = ((positions >> shift) & mask) as usize;
                for ((state, heuristic), next) in successors.iter_mut().zip(maze[id].next) {
                    *state |= (next as u64) << shift;
                    *heuristic = (*heuristic).max(maze[next].distance);
                }
            }

            for (state, heuristic) in successors {
                let next_score = distance + 1 + heuristic;
                buckets[(next_score - score) as usize].push((distance + 1, state));
            }
        };

        part2 *= region_distance as u64;
    }

    (part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils;

    #[test]
    fn test_part1() {
        let (part1, _) = run("###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
");
        assert_eq!(part1, 48384);
    }

    #[test]
    fn test_part2() {
        let (_, part2) = run("###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
");
        assert_eq!(part2, 11424);
    }

    #[test]
    fn test_real() {
        let input = utils::read_input(2026, 10);
        let (part1, part2) = run(&input);

        assert_eq!(part1, 52201304064);
        assert_eq!(part2, 1094862744);
    }
}


