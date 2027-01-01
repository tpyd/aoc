fn shortest_period(barcode: &str) -> usize {
    'candidate: for period in 1..barcode.len() {
        let mut instructions = vec![b'?'; period];

        for chunk in barcode.as_bytes().chunks(period) {
            for (slot, &color) in instructions.iter_mut().zip(chunk) {
                if color == b'?' {
                    continue;
                }

                if *slot == b'?' {
                    *slot = color;
                } else if *slot != color {
                    continue 'candidate;
                }
            }
        }

        return period;
    }

    barcode.len()
}

pub fn run(input: &str) -> (usize, usize) {
    let part1 = input.lines().map(shortest_period).sum();
    let part2 = shortest_period(&input.lines().collect::<String>());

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
