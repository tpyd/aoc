use std::collections::HashSet;

fn press(num: u32, button_text: &str) -> u32 {
    let button = &button_text[1..button_text.len()-1];
    match button {
        button if button.contains("->") => {
            let from = &button[..1];
            let to = &button[button.len()-1..];
            let numstr = num.to_string().replace(from, to);
            numstr.parse::<u32>().unwrap()
        },
        button if button.starts_with("*") => {
            let mul = &button[1..].parse::<u32>().unwrap();
            if num * mul >= 10_000 {
                return num 
            }
            num * mul
        },
        button if button.starts_with("/") => {
            let div = &button[1..].parse::<u32>().unwrap();
            num / div
        },
        button if button.starts_with("o") => {
            let oct = format!("{num:o}");
            let new = oct.parse::<u32>().unwrap();
            
            if new >= 10_000 {
                return num
            }
            new
        },
        button if button.starts_with("b") => {
            num / 10
        },
        _ => {
            let bnum = button[..1].parse::<u32>().unwrap();
            if num == 0 {
                return bnum;
            }

            if num * 10 + bnum >= 10_000 {
                return num;
            }
            num * 10 + bnum
        }
    }
}

fn iter1(num: u32, sequence: Vec<&str>, buttons: &Vec<&str>, seen: &mut HashSet<u32>) {
    for button in buttons {
        let mut new_sequence = sequence.clone();
        new_sequence.push(button);

        let new_num = press(num, button);

        seen.insert(new_num);

        if new_sequence.len() == 3 {
            continue;
        }

        iter1(new_num, new_sequence, &buttons, seen);
    }
}

fn iter(num: u32, sequence: Vec<&str>, buttons: &Vec<&str>, seen: &mut HashSet<u32>) {
    for button in buttons {
        let mut new_sequence = sequence.clone();
        new_sequence.push(button);
        let new_num = press(num, button);

        if seen.contains(&new_num) {
            continue;
        }

        seen.insert(new_num);

        iter(new_num, new_sequence, &buttons, seen);
    }
}

pub fn run(input: &str) -> (usize, usize) {
    let mut seen: HashSet<u32> = HashSet::new();     
    seen.insert(0);

    let mut buttons = input.trim_end().split(" ").collect::<Vec<&str>>();

    // TODO change to using a stack, not recursive?
    let mut seen1 = HashSet::new();
    iter1(0, Vec::new(), &buttons, &mut seen1);
    let part1 = seen1.iter().sum::<u32>() as usize;
    

    let mut seen2 = HashSet::new();
    iter(0, Vec::new(), &buttons, &mut seen2);
    let part2 = seen2.iter().sum::<u32>() as usize;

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
