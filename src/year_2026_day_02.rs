fn calculate(waypoints: &Vec<char>) -> i32 {
    let sequence = "roygbv";
    let mut pos = sequence.find("r").unwrap() as i32;
    let mut sum = 0;

    for waypoint in waypoints {
        let val = sequence.find(*waypoint).unwrap() as i32;
        let mut d = val - pos; 

        if d <= 0 {
            d += 6;
        }

        sum += d;
        pos = val;
    }

    sum
}

pub fn run(input: &str) -> (i32, i32) {
    let mut waypoints = input.trim_end().chars().collect();
    let part1 = calculate(&waypoints);

    let sort_order = "rvbgyo";
    waypoints.sort_unstable_by(|a, b| sort_order.find(*a).unwrap().cmp(&sort_order.find(*b).unwrap()));
    let part2 = calculate(&waypoints);

    (part1, part2) 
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
