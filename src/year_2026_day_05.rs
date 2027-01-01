use std::collections::VecDeque;

enum Button {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    Octal,
    Backspace,
}

impl Button {
    fn parse(text: &str) -> Self {
        let button = &text[1..text.len() - 1];
        match button {
            "oct" => Self::Octal,
            "bksp" => Self::Backspace,
            _ if let Some((from, to)) = button.split_once("->") => {
                Self::Replace(from.parse().unwrap(), to.parse().unwrap())
            }
            _ if let Some(mul) = button.strip_prefix('*') => Self::Multiply(mul.parse().unwrap()),
            _ if let Some(div) = button.strip_prefix('/') => Self::Divide(div.parse().unwrap()),
            _ => Self::Append(button.parse().unwrap()),
        }
    }

    fn press(&self, num: u32) -> u32 {
        let next = match *self {
            Self::Append(val) => num * 10 + val,
            Self::Multiply(mul) => num * mul,
            Self::Divide(div) => num / div,
            Self::Replace(from, to) => {
                let mut remaining = num;
                let mut result = 0;
                let mut place = 1;
                loop {
                    let digit = remaining % 10;
                    let replacement = if digit == from { to } else { digit };
                    result += replacement * place;
                    remaining /= 10;
                    if remaining == 0 {
                        break result;
                    }
                    place *= 10;
                }
            }
            Self::Octal => {
                let mut remaining = num;
                let mut result = 0;
                let mut place = 1;
                while remaining > 0 {
                    result += (remaining % 8) * place;
                    remaining /= 8;
                    place *= 10;
                }
                result
            }
            Self::Backspace => num / 10,
        };

        if next >= 10_000 { num } else { next }
    }
}

pub fn run(input: &str) -> (u32, u32) {
    let buttons = input.split_whitespace().map(Button::parse).collect::<Vec<_>>();

    let mut queue = VecDeque::from([(0, 0)]);
    let mut part1 = 0;
    let mut part2 = 0;
    let mut seen = [false; 10_000];

    while let Some((num, depth)) = queue.pop_front() {
        let next_depth = depth + 1;
        for button in &buttons {
            let new_num = button.press(num);

            let index = new_num as usize;
            if seen[index] {
                continue;
            }
            seen[index] = true;

            if next_depth <= 3 {
                part1 += new_num;
            }
            part2 += new_num;

            queue.push_back((new_num, next_depth));
        }
    }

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
