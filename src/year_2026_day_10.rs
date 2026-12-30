use std::collections::{HashMap, VecDeque};

const DIRECTIONS: [(isize, isize); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

pub fn run(input: &str) -> (u64, u64) {
    let mut part1 = 1;
    let mut part2 = 1;

    for region in input.split("\n\n") {
        let shelter: Vec<&[u8]> = region.lines().map(str::as_bytes).collect();

        let mut starts = Vec::new();
        let mut distances = vec![vec![u32::MAX; shelter[0].len()]; shelter.len()];
        let mut queue = VecDeque::new();

        let exit_y = shelter.len() - 2;
        for x in 0..shelter[0].len() {
            if shelter[1][x] == b'@' {
                starts.push((x, 1));
            }
            if shelter[exit_y][x] == b'S' {
                distances[exit_y][x] = 0;
                queue.push_back((x, exit_y));
            }
        }

        while let Some((x, y)) = queue.pop_front() {
            let distance = distances[y][x];
            for (dx, dy) in DIRECTIONS {
                let nx = x.wrapping_add_signed(dx);
                let ny = y.wrapping_add_signed(dy);
                if shelter[ny][nx] != b'#' && distances[ny][nx] == u32::MAX {
                    distances[ny][nx] = distance + 1;
                    queue.push_back((nx, ny));
                }
            }
        }

        let remaining = |&(x, y): &(usize, usize)| distances[y][x];
        part1 *= starts.iter().map(remaining).sum::<u32>() as u64;

        let heuristic = |positions: &[(usize, usize)]| positions.iter().map(remaining).max().unwrap();

        let mut score = heuristic(&starts);
        let mut buckets = [Vec::new(), Vec::new(), Vec::new()];
        let mut visited = HashMap::new();
        buckets[0].push((0, starts));

        let region_distance = loop {
            if buckets[0].is_empty() {
                let advance = buckets.iter().position(|b| !b.is_empty()).unwrap();
                buckets.rotate_left(advance);
                score += advance as u32;
            }
            let (distance, positions) = buckets[0].pop().unwrap();

            if visited.get(&positions).is_some_and(|&best| best <= distance) {
                continue;
            }

            if score == distance {
                break distance;
            }

            for (dx, dy) in DIRECTIONS {
                let mut new_pos = Vec::with_capacity(positions.len());

                for &(x, y) in &positions {
                    let nx = x.wrapping_add_signed(dx);
                    let ny = y.wrapping_add_signed(dy);

                    new_pos.push(match shelter[ny][nx] {
                        b'#' => (x, y),
                        _ => (nx, ny),
                    });
                }

                let next_score = distance + 1 + heuristic(&new_pos);
                buckets[(next_score - score) as usize].push((distance + 1, new_pos));
            }

            visited.insert(positions, distance);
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
