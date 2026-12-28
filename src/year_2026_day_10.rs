use std::collections::{BinaryHeap, HashMap, VecDeque};

#[derive(Debug, PartialEq, Eq)]
struct Data {
    distance: i32,
    score: i32,
    positions: Vec<(i32, i32)>
}

impl Data {
    fn new(distance: i32, score: i32, positions: Vec<(i32, i32)>) -> Self {
        Self { distance, score, positions } 
    }
}

impl Ord for Data {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.score.cmp(&other.score).reverse()
    }
}

impl PartialOrd for Data {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.score.partial_cmp(&other.score)?.reverse())
    }
}

pub fn run(input: &str) -> (u64, u64) {
    let mut part1 = 1;
    let mut part2 = 1;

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

        let width = (shelter[shelter.len()-2].iter().position(|x| *x == 'S').unwrap()) as i32;
        let height = (shelter.len() - 2) as i32;

        fn distance(distance: i32, positions: &Vec<(i32, i32)>, width: i32, height: i32) -> i32 {
            distance + positions.iter().map(|(x, y)| width - x + height - y).max().unwrap()
        }

        let directions: Vec<(i32, i32)> = vec![(1, 0), (-1, 0), (0, 1), (0, -1)];

        let mut heap = BinaryHeap::new();
        let mut visited: HashMap<Vec<(i32, i32)>, i32> = HashMap::new();
        let mut best_distance = i32::MAX;
        heap.push(Data::new(0, distance(0, &vec![(0, 0)], width, height), starts));

        while !heap.is_empty() {
            let data = heap.pop().unwrap();

            if data.distance > best_distance {
                break;
            }

            if visited.contains_key(&data.positions) && visited[&data.positions] <= data.distance {
                continue;
            }

            visited.insert(data.positions.clone(), data.distance);

            if data.positions.iter().all(|(x, y)| shelter[*y as usize][*x as usize] == 'S') {
                best_distance = data.distance;
                continue;
            }

            for (dx, dy) in &directions {
                let mut new_pos = Vec::new();

                for (x, y) in &data.positions {
                    let nx = x + dx;
                    let ny = y + dy;

                    if shelter[ny as usize][nx as usize] != '#' {
                        new_pos.push((nx, ny));
                    } else {
                        new_pos.push((*x, *y));
                    }
                }

                let distance = distance(data.distance, &new_pos, width, height);
                heap.push(Data::new(data.distance + 1, distance, new_pos));
            }
        }

        part2 *= best_distance as u64;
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
