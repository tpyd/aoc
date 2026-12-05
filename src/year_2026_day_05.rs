use std::collections::{HashSet, VecDeque};

fn press(num: u32, button_text: &str) -> u32 {
    let button = &button_text[1..button_text.len()-1];
    match button {
        button if button.contains("-") => {
            let from = &button[..1];
            let to = &button[button.len()-1..];
            num.to_string().replace(from, to).parse().unwrap()
        },
        button if button.starts_with("*") => {
            let mul = &button[1..].parse::<u32>().unwrap();
            match num * mul >= 10_000 {
                true => return num,
                false => num * mul,
            }
        },
        button if button.starts_with("/") => {
            let div = &button[1..].parse::<u32>().unwrap();
            num / div
        },
        button if button.starts_with("o") => {
            let oct = format!("{num:o}").parse::<u32>().unwrap();
            match oct >= 10_000 {
                true => return num,
                false => oct
            }
        },
        button if button.starts_with("b") => {
            num / 10
        },
        _ => {
            let val = button.parse::<u32>().unwrap();
            if num == 0 {
                return val;
            }
            
            let new = num * 10 + val;
            match new >= 10_000 {
                true => return num,
                false => new
            }
        }
    }
}

pub fn run(input: &str) -> (u32, u32) {
    let buttons = input.trim_end().split(" ").collect::<Vec<&str>>();

    let mut stack: VecDeque<(u32, Vec<&str>)> = VecDeque::new();
    stack.push_back((0, Vec::new()));
    let mut seen_part1 = HashSet::new();
    let mut seen_part2 = HashSet::new();

    while !stack.is_empty() {
        let (num, sequence) = stack.pop_front().unwrap();

        for button in &buttons {
            let mut new_sequence = sequence.clone();
            new_sequence.push(button);

            let new_num = press(num, button);

            if new_sequence.len() <= 3 {
                seen_part1.insert(new_num);
            }

            if seen_part2.contains(&new_num) {
                continue;
            }

            seen_part2.insert(new_num);

            stack.push_back((new_num, new_sequence));
        }
    }

    let part1 = seen_part1.iter().sum::<u32>();
    let part2 = seen_part2.iter().sum::<u32>();

    (part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils;

    #[test]
    fn test_part1() {
        let (part1, _) = run("[9] [*9] [/2] [1->9] [oct] [bksp]
");
        assert_eq!(part1, 4268);
    }

    #[test]
    fn test_part2() {
        let (_, part2) = run("[9] [*9] [/2] [1->9] [oct] [bksp]
");
        assert_eq!(part2, 35332647);
    }

    #[test]
    fn test_real() {
        let input = utils::read_input(2026, 5);
        let (part1, part2) = run(&input);

        assert_eq!(part1, 19411);
        assert_eq!(part2, 40602650);
    }
}
