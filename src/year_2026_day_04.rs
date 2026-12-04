fn find(barcode: &str) -> usize {
    'size: for instruction_size in 1..=barcode.len() {
        let mut instructions = ['?'].repeat(instruction_size);

        for chunk in barcode.chars().collect::<Vec<char>>().chunks(instruction_size) {
            for (i, c) in chunk.iter().enumerate() {
                if instructions[i] != *c && instructions[i] != '?' && *c != '?' {
                    continue 'size;
                }

                if *c == '?' {
                    continue;
                }

                instructions[i] = *c;
            }
        }

        return instruction_size;
    }

    unreachable!();
}

pub fn run(input: &str) -> (usize, usize) {
    let mut part1 = 0;

    for line in input.lines() {
        part1 += find(line);
    }

    let part2_input: String = input.lines().collect();
    let part2 = find(&part2_input);

    (part1, part2) 
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils;

    #[test]
    fn test_part1() {
        let (part1, _) = run("rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
");
        assert_eq!(part1, 16);

        let (part1, _) = run("rgbrgbrgbr");
        assert_eq!(part1, 3);
        let (part1, _) = run("?rv");
        assert_eq!(part1, 2);
        let (part1, _) = run("o??v???y");
        assert_eq!(part1, 5);
        let (part1, _) = run("??bg?v??");
        assert_eq!(part1, 4);
        let (part1, _) = run("??b?????");
        assert_eq!(part1, 1);
        let (part1, _) = run("???");
        assert_eq!(part1, 1);
    }

    #[test]
    fn test_part2() {
        let (_, part2) = run("rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
");
        assert_eq!(part2, 16);
    }

    #[test]
    fn test_real() {
        let input = utils::read_input(2026, 4);
        let (part1, part2) = run(&input);

        assert_eq!(part1, 8122);
        assert_eq!(part2, 1902);
    }
}
