fn normalize_ranges(ranges: &Vec<(i64, i64)>) -> Vec<(i64, i64)> {
    let mut new: Vec<(i64, i64)> = Vec::new();

    let mut old = ranges.clone();
    old.sort_unstable_by_key(|x| x.0);

    for (start, end) in old {
        if start > end {
            continue;
        }
        if let Some(last) = new.last_mut() {
            if start <= last.1 + 1 {
                last.1 = last.1.max(end);
                continue;
            }
        }
        new.push((start, end));
    }

    new
}

pub fn run(input: &str) -> (i64, i64) {
    let mut acc = 2026;

    for line in input.lines() {
        let words: Vec<&str> = line.split_whitespace().collect();

        if words.len() > 6 {
            let val = words[8].parse::<i64>().unwrap(); 
            match words[7] {
                "<" => {
                    if acc >= val {
                        continue;
                    }
                },
                ">" => {
                    if acc <= val {
                        continue;
                    }
                },
                _ => panic!()
            }
        }

        match words[2] {
            "acc" => {
                let val = words[4].parse::<i64>().unwrap();
                acc = acc + val;
            },
            _ => {
                let val = words[2].parse::<i64>().unwrap();
                acc = val - acc;
            }
        }
    }

    let mut ranges = vec![(2026i64, 2026i64)];

    for line in input.lines().rev() {
        let words: Vec<&str> = line.split_whitespace().collect();

        if words.len() < 6 {
            match words[2] {
                "acc" => {
                    let val = words[4].parse::<i64>().unwrap();
                    for i in 0..ranges.len() {
                        ranges[i].0 -= val;
                        ranges[i].1 -= val;
                    }
                },
                _ => {
                    let val = words[2].parse::<i64>().unwrap();
                    for i in 0..ranges.len() {
                        let (start, end) = ranges[i];
                        ranges[i].0 = val - end;
                        ranges[i].1 = val - start;
                    }
                }
            }
        } else {
            let mut new_values: Vec<(i64, i64)> = Vec::new();
            let check = words[8].parse::<i64>().unwrap();

            for (start, end) in &ranges {
                // Condition did nothing
                let (newstart, newend);
                if words[7] == "<" {
                    newstart = start.max(&check);
                    newend = end;
                } else {
                    newstart = start;
                    newend = end.min(&check);
                }

                if newstart <= newend {
                    new_values.push((*newstart, *newend));
                }

                // Condition was hit
                let (mut newstart2, mut newend2);
                match words[2] {
                    "acc" => {
                        let val = words[4].parse::<i64>().unwrap();
                        newstart2 = start - val;
                        newend2 = end - val;
                    },
                    _ => {
                        let val = words[2].parse::<i64>().unwrap();
                        newstart2 = val - end;
                        newend2 = val - start;
                    }
                }

                if words[7] == "<" {
                    newend2 = newend2.min(check - 1);
                } else {
                    newstart2 = newstart2.max(check + 1);
                }

                if newstart2 <= newend2 {
                    new_values.push((newstart2, newend2));
                }
            }

            ranges = new_values;
        }

        ranges = normalize_ranges(&ranges);
    }

    let mut part2 = 0;
    for (start, end) in ranges {
        part2 += end - start + 1;
    }

    (acc, part2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils;

    #[test]
    fn test_part1() {
        let (part1, _) = run("acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
");
        assert_eq!(part1, 3545);
    }

    #[test]
    fn test_part2() {
        let (_, part2) = run("acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
");
        assert_eq!(part2, 40);
    }

    #[test]
    fn test_real() {
        let input = utils::read_input(2026, 11);
        let (part1, part2) = run(&input);

        assert_eq!(part1, 72868401);
        assert_eq!(part2, 164736385483806);
    }
}
