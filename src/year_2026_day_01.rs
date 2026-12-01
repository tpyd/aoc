use std::collections::HashMap;

pub fn run(input: &str) -> (u32, u32) {
    let mut hashmap: HashMap<u32, u32> = HashMap::new();

    for line in input.lines() {
        let num = line.parse::<u32>().unwrap();

        if hashmap.contains_key(&num) {
            let value = hashmap.get_mut(&num).unwrap();
            *value += 1;
        } else {
            hashmap.insert(num, 1);
        }
    }

    let mut vec = Vec::from_iter(hashmap.iter());
    vec.sort_unstable_by(|a, b| b.1.cmp(a.1));

    let part1 = vec.iter().take(3).map(|x| x.0).product();
    let part2 = vec.iter().rev().take(3).map(|x| x.0).product();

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
