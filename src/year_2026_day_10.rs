use std::collections::{HashMap, VecDeque};

pub fn run(input: &str) -> (u64, u64) {
    let mut part1 = 1;

    for region in input.split("\n\n") {
        let shelter: Vec<Vec<char>> = region
            .lines()
            .map(|r| r.chars().collect())
            .collect();

        let mut starts: Vec<(i32, i32)> = Vec::new();

        for y in 0..shelter.len() {
            for x in 0..shelter[0].len() {
                if shelter[y][x] == '@' {
                    starts.push((x as i32, y as i32));
                }
            }
        }

        let directions: Vec<(i32, i32)> = vec![(1, 0), (-1, 0), (0, 1), (0, -1)];

        let mut region_total = 0;

        for start in starts {
            let mut stack = VecDeque::new();
            let mut visited: HashMap<(i32, i32), i32> = HashMap::new();
            let mut best_distance = i32::MAX;
            stack.push_back((0, start));


            while !stack.is_empty() {
                let (distance, (x, y)) = stack.pop_front().unwrap();

                if distance > best_distance {
                    break;
                }

                if visited.contains_key(&(x, y)) && visited[&(x, y)] < distance {
                    continue;
                }

                visited.insert((x, y), distance);

                if shelter[y as usize][x as usize] == 'S' {
                    best_distance = distance;
                }

                for (dx, dy) in &directions {
                    let nx = x + dx;
                    let ny = y + dy;

                    if shelter[ny as usize][nx as usize] == '#' {
                        continue;
                    }

                    stack.push_back((distance + 1, (nx, ny)));
                }
            }

            region_total += best_distance;
        }

        part1 *= region_total as u64;
    }

    (part1, 0)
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
    //
    // #[test]
    // fn test_part2() {
    //     let (_, part2) = run("57");
    //     assert_eq!(part2, 193050);
    // }
    //
    // #[test]
    // fn test_real() {
    //     let input = utils::read_input(2026, 10);
    //     let (part1, part2) = run(&input);
    //
    //     assert_eq!(part1, 36376469);
    //     assert_eq!(part2, 284762202);
    // }
}
