fn find(i: i64, seed: &str) -> char {
    if i <= seed.len() as i64 {
        let chars: Vec<char> = seed.chars().collect();
        return chars[i as usize - 1];
    }
    
    // TODO change variable names
    let p = i - seed.len() as i64;
    let mut chunk = (2 * p).isqrt();
    if 2 * p > chunk * (chunk + 1) {
        chunk += 1; 
    }

    let end_of_chunk = chunk * (chunk + 1) / 2;
    let d = end_of_chunk - p;

    find(chunk + d, seed)
}

pub fn run(input: &str) -> (String, String) {
    let lines: Vec<&str> = input.lines().collect();
    
    let seed = lines[0].split(" ").last().unwrap().to_owned();
    let start = lines[1].split(" ").last().unwrap().parse::<usize>().unwrap();
    let len = lines[2].split(" ").last().unwrap().parse::<usize>().unwrap();

    let mut passwordletters = Vec::new();
    for i in 0..len {
        let letter = find(start as i64 + i as i64, &seed);
        passwordletters.push(letter);
    }
    let part1: String = passwordletters.iter().collect(); 


    let mut passwordletters2 = Vec::new();
    for i in 0..len {
        let letter = find(start as i64 + 100_000_000_000_000 + i as i64, &seed);
        passwordletters2.push(letter);
    }
    let part2: String = passwordletters2.iter().collect(); 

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
