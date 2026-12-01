use std::collections::HashMap;

pub fn run(input: &str) -> (u32, u32) {
    let mut hashmap: HashMap<u32, u32> = HashMap::new();

    let nums = input
        .lines()
        .map(|num| num
            .parse::<u32>()
            .unwrap());

    for num in nums {
        hashmap
            .entry(num)
            .and_modify(|counter| *counter += 1)
            .or_insert(1);
    }

    let mut vec = Vec::from_iter(hashmap.iter());
    vec.sort_unstable_by(|a, b| a.1.cmp(b.1));

    let part1 = vec.iter().rev().take(3).map(|x| x.0).product();
    let part2 = vec.iter().take(3).map(|x| x.0).product();

    (part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils;

    #[test]
    fn test_part1() {
        let (part1, _) = run("57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
");
        assert_eq!(part1, 186276);
    }

    #[test]
    fn test_part2() {
        let (_, part2) = run("57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
");
        assert_eq!(part2, 193050);
    }

    #[test]
    fn test_real() {
        let input = utils::read_input(2026, 1);
        let (part1, part2) = run(&input);

        assert_eq!(part1, 36376469);
        assert_eq!(part2, 284762202);
    }
}
