use std::collections::HashSet;

fn press(num: u32, button_text: &str) -> u32 {
    let mut button = button_text;
    if !button_text.is_empty() {
        button = &button_text[1..button_text.len()-1];
    }
    // dbg!(&button);
    match button {
        button if button.is_empty() => num,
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

fn iter(num: u32, sequence: Vec<&str>, buttons: &Vec<&str>, seen: &mut HashSet<u32>) {
    // if sequence.len() >= buttons.len() {
    //     // seen.insert(num);
    //     return;
    // }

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
    buttons.push("");

    dbg!(&buttons);

    for button1 in &buttons {
        let num1 = press(0, button1);
        // dbg!(&num1);
        for button2 in &buttons {
            let num2 = press(num1, button2);
            for button3 in &buttons {
                let num3 = press(num2, button3);
                // dbg!(format!("{num3}: {button1}{button2}{button3}"));
                if !seen.contains(&num3) {
                    // dbg!(format!("{num3}: {button1}{button2}{button3}"));
                    seen.insert(num3);
                }
            }
        }
    }

    let part1 = seen.iter().sum::<u32>() as usize;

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
