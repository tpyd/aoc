use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Direction {
    Left,
    Right,
    Top,
    Bottom
}

fn bfs(start: (isize, isize), end: (isize, isize), map: &Vec<Vec<char>>) -> u64 {
    let mut stack = VecDeque::new();
    stack.push_back((start, 0));

    let directions = vec![(1, 0), (-1, 0), (0, 1), (0, -1)];
    let mut visited = HashSet::new();

    while !stack.is_empty() {
        let ((x, y), cost) = stack.pop_front().unwrap();

        if (x, y) == end {
            return cost;
        }

        if visited.contains(&(x, y)) {
            continue;
        }

        visited.insert((x, y));

        for (dx, dy) in &directions {
            let nx = x + dx;
            let ny = y + dy;
            
            // Bounds check
            if nx < 0 || ny < 0 || nx >= map.len() as isize || ny >= map.len() as isize {
                continue;
            }

            if map[ny as usize][nx as usize] == '#' {
                continue;
            }

            stack.push_back(((nx, ny), cost+1));
        }
    }
    
    u64::MAX
}

fn dir_to_coords(dir: Direction, maplen: usize) -> (isize, isize) {
    let index = (maplen / 2) as isize;
    match dir {
        Direction::Left => (0, index),
        Direction::Right => (maplen as isize - 1, index),
        Direction::Top => (index, 0),
        Direction::Bottom => (index, maplen as isize - 1)
    }
}

fn direction_mundane_costs(map: &Vec<Vec<char>>) -> HashMap<Direction, HashMap<Direction, u64>> {
    let mut costs = HashMap::new(); 

    let directions = vec![Direction::Left, Direction::Right, Direction::Top, Direction::Bottom];

    for start_dir in &directions {
        let start = dir_to_coords(*start_dir, map.len());
        let mut direction_costs = HashMap::new();

        for end_dir in &directions {
            let end = dir_to_coords(*end_dir, map.len());
            let cost = bfs(start, end, map);
            direction_costs.insert(*end_dir, cost);
        }

        costs.insert(*start_dir, direction_costs);
    }
    
    costs
}

#[derive(Debug, PartialEq, Eq)]
struct Data {
    position: (isize, isize),
    direction: Direction,
    score: u64
}

impl Data {
    fn new(position: (isize, isize), direction: Direction, score: u64) -> Self {
        Self { position, direction, score } 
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

fn dijkstra(start: ((isize, isize), Direction), end: ((isize, isize), Direction), map: &Vec<Vec<char>>, level_costs: &HashMap<char, HashMap<Direction, HashMap<Direction, u64>>>) -> u64 {
    let directions = vec![Direction::Left, Direction::Right, Direction::Top, Direction::Bottom];

    let mut heap = BinaryHeap::new();
    let mut visited: HashMap<((isize, isize), Direction), u64> = HashMap::new();
    let mut best_score = u64::MAX;
    heap.push(Data::new(start.0, start.1, 0));

    while !heap.is_empty() {
        let data = heap.pop().unwrap();

        if data.score > best_score {
            break;
        }

        if visited.contains_key(&(data.position, data.direction)) && visited[&(data.position, data.direction)] <= data.score {
            continue;
        }

        visited.insert((data.position.clone(), data.direction), data.score);

        if data.position == end.0 && data.direction == end.1 {
            best_score = data.score;
            continue;
        }

        let (x, y) = data.position;
        let current_room = map[y as usize][x as usize];

        for dir in &directions {
            if *dir == data.direction {
                continue;
            }

            let cost = level_costs.get(&current_room).unwrap().get(&data.direction).unwrap().get(&dir).unwrap();

            if *cost == u64::MAX {
                continue;
            }

            let new_cost = cost + data.score;

            heap.push(Data::new(data.position, *dir, new_cost));
        }

        // Crossing maps
        let (dx, dy, new_dir) = match data.direction {
            Direction::Left => (-1, 0, Direction::Right),
            Direction::Right => (1, 0, Direction::Left),
            Direction::Top => (0, -1, Direction::Bottom),
            Direction::Bottom => (0, 1, Direction::Top)
        };
        
        let nx = x + dx;
        let ny = y + dy;
        if nx < 0 || ny < 0 || nx >= map.len() as isize || ny >= map.len() as isize {
            continue;
        }
        heap.push(Data::new((nx, ny), new_dir, data.score + 1));
    }

    best_score
}

fn direction_recursive_costs(map: &Vec<Vec<char>>, level_costs: &HashMap<char, HashMap<Direction, HashMap<Direction, u64>>>) -> HashMap<Direction, HashMap<Direction, u64>> {
    let mut costs = HashMap::new(); 

    let directions = vec![Direction::Left, Direction::Right, Direction::Top, Direction::Bottom];

    for start_dir in &directions {
        let start = (dir_to_coords(*start_dir, map.len()), *start_dir);
        let mut direction_costs = HashMap::new();

        for end_dir in &directions {
            let end = (dir_to_coords(*end_dir, map.len()), *end_dir);
            let cost = dijkstra(start, end, map, level_costs);
            direction_costs.insert(*end_dir, cost);
        }

        costs.insert(*start_dir, direction_costs);
    }
    
    costs
}

pub fn run(input: &str) -> (u64, Option<u64>) {
    let mut rooms = HashMap::new();

    for room in input.split("\n\n\n") {
        let groups: Vec<&str> = room.split("\n\n").collect();

        let room_name_chars = &groups[0].chars().collect::<Vec<char>>();
        let room_name = room_name_chars[6];
        let recursion: Vec<Vec<char>> = groups[1].split_whitespace().map(|x| x.chars().collect()).collect();
        let mundane: Vec<Vec<char>> = groups[2].split_whitespace().map(|x| x.chars().collect()).collect();

        rooms.insert(room_name, (recursion, mundane));
    }

    // dbg!(&rooms);
    let mut cost: HashMap<usize, HashMap<char, HashMap<Direction, HashMap<Direction, u64>>>> = HashMap::new();

    for level in 0..10 {  // TODO technically only need first 8, only one we need on last level is room T
        let mut room_costs = HashMap::new();

        for (room, (recursive, mundane)) in rooms.iter() {
            if level == 0 {
                // Mundane 
                let direction_costs = direction_mundane_costs(mundane);
                room_costs.insert(*room, direction_costs);
            } else {
                // Recursive
                // Use level-1 in cost lookup
                let inner_level_costs = cost.get(&(level-1)).unwrap();
                let direction_costs = direction_recursive_costs(recursive, inner_level_costs);
                room_costs.insert(*room, direction_costs);
            }
        }

        cost.insert(level, room_costs);
    }

    // dbg!(&cost);

    // let t_room = &rooms.get(&'T').unwrap().0;
    // let map_size = t_room.len() as isize;
    // let index = map_size / 2;
    let part1 = cost.get(&9).unwrap().get(&'T').unwrap().get(&Direction::Left).unwrap().get(&Direction::Right).unwrap();
    // let part1 = dijkstra(((0, index), Direction::Left), ((map_size-1, index), Direction::Right), &t_room, level_costs);

    (*part1, None)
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
