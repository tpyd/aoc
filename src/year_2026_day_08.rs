fn find(mut i: usize, seed: &[u8]) -> u8 {
    let sl = seed.len();

    while i > sl {
        i -= sl;
        let mut c = (2 * i).isqrt();
        if 2 * i > c * (c + 1) {
            c += 1; 
        }
        i = c * (c + 1) / 2 - i + c;
    }

    seed[i-1]
}

pub fn run(input: &str) -> (String, String) {
    let lines: Vec<&str> = input.lines().collect();
    
    let seed = lines[0].split(" ").last().unwrap().as_bytes().to_owned();
    let start = lines[1].split(" ").last().unwrap().parse::<usize>().unwrap();
    let len = lines[2].split(" ").last().unwrap().parse::<usize>().unwrap();

    let mut part1 = String::with_capacity(len);
    let mut part2 = String::with_capacity(len);

    for i in 0..len {
        let part1_letter = find(start + i, &seed);
        part1.push(part1_letter as char);

        let part2_letter = find(start + 100_000_000_000_000 + i, &seed);
        part2.push(part2_letter as char);
    }

    (part1, part2) 
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils;

    #[test]
    fn test_part1() {
        let (part1, _) = run("Seed: abcde
Password start: 60
Password length: 8
");
        assert_eq!(part1, "dceacbed");
    }

    #[test]
    fn test_part2() {
        let (_, part2) = run("Seed: abcde
Password start: 60
Password length: 8
");
        assert_eq!(part2, "edebcaac");
    }

    #[test]
    fn test_real() {
        let input = utils::read_input(2026, 8);
        let (part1, part2) = run(&input);

        assert_eq!(part1, "kqrbhfpvqrpfkqrb");
        assert_eq!(part2, "bhffprqvpbhqkfqv");
    }
}
