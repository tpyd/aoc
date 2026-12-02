fn calculate(waypoints: &str) -> i32 {
    let sequence = "roygbv";
    let mut pos = sequence.find("r").unwrap();
    let mut sum = 0;

    for waypoint in waypoints.chars() {
        let val = sequence.find(waypoint).unwrap();
        let mut d = val as i32 - pos as i32; 

        if d == 0 {
            d += 6;
        }

        if d < 0 {
            d = 6 + d;
        }

        sum += d;
        pos = val;
    }

    sum
}

pub fn run(input: &str) -> (u32, u32) {
    let sequence = "roygbv";
    let mut pos = sequence.find("r").unwrap();
    let mut sum = 0;

    for waypoint in input.trim_end().chars() {
        let val = sequence.find(waypoint).unwrap();
        let mut d = val as i32 - pos as i32; 

        if d == 0 {
            d += 6;
        }

        if d < 0 {
            d = 6 + d;
        }

        sum += d;
        pos = val;
    }

    // Part 2
    let sortlist = "rvbgyo";
    let mut pos = sequence.find("r").unwrap();
    let mut vec = input.trim_end().chars().collect::<Vec<char>>();
    vec.sort_unstable_by(|a, b| sortlist.find(*a).unwrap().cmp(&sortlist.find(*b).unwrap()));
    let waypoints = vec.iter().collect::<String>();

    let part2 = calculate(&waypoints) as u32;
    // let mut hashmap = HashMap::new();
    // for waypoint in input.trim_end().chars() {
    //     hashmap.entry(waypoint).and_modify(|counter| *counter += 1).or_insert(1);
    // }
    //
    // let r = hashmap.get(&'r');
    // let o = hashmap.get(&'o');
    // let y = hashmap.get(&'y');
    // let g = hashmap.get(&'g');
    // let b = hashmap.get(&'b');
    // let v = hashmap.get(&'v');
    //
    // let mut part2 = 0;
    // if let Some(num) = r {
    //     part2 += num * 6;
    // } else {
    //     part2 += 1;
    // }
    //
    // if let Some(num) = v {
    //     part2 += num * 6;
    // } else {
    //     part2 += 1;
    // }
    //
    // if let Some(num) = b {
    //     part2 += num * 6;
    // } else {
    //     part2 += 1;
    // }
    //
    // if let Some(num) = g {
    //     part2 += num * 6;
    // } else {
    //     part2 += 1;
    // }
    //
    // if let Some(num) = y {
    //     part2 += num * 6;
    // } else {
    //     part2 += 1;
    // }
    //
    // if let Some(num) = o {
    //     part2 += num * 6;
    // } else {
    //     part2 += 1;
    // }

    (sum as u32, part2) 
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils;

    #[test]
    fn test_part1() {
        let (part1, _) = run("obbvb");
        assert_eq!(part1, 16);

        let (part1, _) = run("roygbv");
        assert_eq!(part1, 11);

        let (part1, _) = run("vbgyor");
        assert_eq!(part1, 30);

        let (part1, _) = run("vvvvvv");
        assert_eq!(part1, 35);
    }

    #[test]
    fn test_part2() {
        let (_, part2) = run("rybryb");
        assert_eq!(part2, 32);

        let (_, part2) = run("vrvbvg");
        assert_eq!(part2, 33);

        let (_, part2) = run("groovyyoyo");
        assert_eq!(part2, 55);

        let (_, part2) = run("roygbvroygbvroygbv");
        assert_eq!(part2, 103);
    }

    #[test]
    fn test_real() {
        let input = utils::read_input(2026, 2);
        let (part1, part2) = run(&input);

        assert_eq!(part1, 3958);
        assert_eq!(part2, 6511);
    }
}
