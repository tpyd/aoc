use std::collections::{HashMap, HashSet, VecDeque};

fn find(lights: &HashMap<u32, HashSet<u32>>) -> String {
    let target = if lights.len() > 10 { 2026 } else { 7 };

    let mut distances: HashMap<u32, usize> = HashMap::new();
    let mut stack = VecDeque::new();
    stack.push_back((target, 0));

    while !stack.is_empty() {
        let (current_light, distance) = stack.pop_front().unwrap();
        let neighbours = lights[&current_light].clone();
        dbg!(&current_light, &distance, &neighbours);
        for neighbour in &neighbours {
            if distances.contains_key(neighbour) {
               continue;
            }

            distances.insert(*neighbour, distance + 1);
            stack.push_back((*neighbour, distance + 1));
        }
    }

    let light1 = distances[&1] as i32;
    let light2 = distances[&2] as i32;
    let light3 = distances[&3] as i32;
    dbg!(&light1, &light2, &light3);

    let l1x: i32;
    let l1y: i32;
    let l2x: i32;
    let l2y: i32;
    let l3x: i32;
    let l3y: i32;
    if lights.len() > 10 {
        l1x = 47;
        l1y = 30;
        l2x = 29;
        l2y = 59;
        l3x = 56;
        l3y = 35;
    } else {
        l1x = 11;
        l1y = 20;
        l2x = 10;
        l2y = 22;
        l3x = 12;
        l3y = 20;
    }

    for y in 0..1000 {
        for x in 0..1000 {
            let l1dist = (l1x - x).abs() + (l1y - y).abs();
            let l2dist = (l2x - x).abs() + (l2y - y).abs();
            let l3dist = (l3x - x).abs() + (l3y - y).abs();

            if l1dist == light1 && l2dist == light2 && l3dist == light3 {
                return format!("{x},{y}");
            }
        }
    }

    unreachable!();
}

pub fn run(input: &str) -> (u32, String) {
    dbg!("i");
    let mut lights: HashMap<u32, HashSet<u32>> = HashMap::new();

    // TODO store edges and nodes instead?
    for line in input.lines() {
        let (light_str, connections_str) = line.split_once('-').unwrap();
        let light = light_str.parse::<u32>().unwrap();
        let connections: HashSet<u32> = connections_str
            .split(',')
            .map(|x| x.parse::<u32>().unwrap())
            .collect();

        lights
            .entry(light)
            .and_modify(|x| { *x = x.union(&connections).copied().collect() })
            .or_insert(HashSet::from(connections.clone()));

        // Reverse connections
        for connected in &connections {
            lights.entry(*connected)
                .and_modify(|x| { x.insert(light); })
                .or_insert({
                    let mut hashset = HashSet::new();
                    hashset.insert(light);
                    hashset
                });
        }
    }

    dbg!(&lights);

    // distance from 1,2,3 to 2026
    let part2 = find(&lights); 

    let mut part1 = 0;

    for light in &lights {
        // dbg!(&light.1.len());
    }

    loop {
        if lights.len() <= 1 {
            for key in lights.keys() {
                part1 = *key;
            }
            break;
        }

        let extracted: Vec<(u32, HashSet<u32>)> = lights.extract_if(|_, v| v.len() <= 2).collect();
        // dbg!(&extracted);

        for (light, connections) in extracted {
            for inner_light in connections {
                // dbg!(format!("Removing {light} on light {inner_light}"));
                let inner = lights.get_mut(&inner_light).unwrap();
                inner.remove(&light);
            }
        }

        // dbg!(&lights);
    }

    (part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils;

    #[test]
    fn test_part1() {
        let (part1, _) = run("7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
");
        assert_eq!(part1, 6);
    }

    #[test]
    fn test_part2() {
        let (_, part2) = run("7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
");
        assert_eq!(part2, "12,22");
    }

    #[test]
    fn test_real() {
        let input = utils::read_input(2026, 6);
        let (part1, part2) = run(&input);

        assert_eq!(part1, 603);
        assert_eq!(part2, "27,45");
    }
}
