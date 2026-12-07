use std::collections::{HashMap, HashSet};

fn find(location: &str, parent: &str, instructions: &HashMap<&str, Vec<&str>>, banlist: &mut HashSet<&str>) -> Option<(i32, i32)> {
    dbg!(&location);
    let instructionresultlist = instructions.get(&location);

    let mut reverse_instructions = Vec::new();
    for (k, v) in instructions {
        for instruction in v {
            if instruction.contains(&location) {
                reverse_instructions.push((k, instruction));
            }
        }
    }
    dbg!(&reverse_instructions);

    if instructionresultlist.is_none() {
        return None;
    }

    
    let mut reverse_lookup = false;
    if instructionresultlist.is_some() {
        dbg!(&parent);
        dbg!(&instructionresultlist);
        for instruction in instructionresultlist.unwrap() {
            if instruction.contains(&parent) {
                reverse_lookup = true;
            }
        }
    }
    dbg!(reverse_lookup);

    if reverse_lookup {
        // if in between, try those and reverse it
        dbg!("Reverse lookup");
        let mut candidates = Vec::new();
        for (k, v) in instructions {
            for instruction in v {
                if instruction.contains("+") || instruction.contains("-") {
                    continue;
                }
                if instruction.contains(&location) {
                    candidates.push((k, instruction));
                }
            }
        }
        for candidate in candidates {
            if *candidate.0 == parent {
                continue;
            }
            let words: Vec<&str> = candidate.1.split(" ").collect();
            if words[1] == parent || words[3] == parent {
                continue;
            }
            dbg!(&candidate);
            let wordindex = if words[1] == location { 3 } else { 1 };
            dbg!("CHECKING", &candidate.0, &words[wordindex]);
            let location1 = find(candidate.0, location, instructions, banlist);
            let location2 = find(words[wordindex], location, instructions, banlist);

            // TODO
            dbg!(location1);
            dbg!(location2);
        }

        return None;
    }

    for instruction in instructionresultlist.unwrap() { 
        if instruction.starts_with("+") || instruction.starts_with("-") {
            let words: Vec<&str> = instruction.split(" ").collect();
            let from = words[2];

            let coords = words[0];
            let (dx, dy) = coords.split_once(",").unwrap();
            let result = find(from, location, instructions, banlist);
            let mut x: i32 = 0;
            let mut y: i32 = 0;
            if result.is_none() {
                // Can be same location as another point
                // dbg!("Checking", location);
                let mut same_location = Vec::new();
                for (k, v) in instructions {
                    if v.contains(&instruction) && *k != location {
                        same_location.push(k);
                    }
                }
                // dbg!(&same_location);

                for o in same_location {
                    // dbg!(&o);
                    let new = find(o, location, instructions, banlist);
                    if new.is_some() {
                        x = new.unwrap().0;
                        y = new.unwrap().1;
                    }
                }
            } else {
                (x, y) = result.unwrap();
            }
            let nx = x + dx.parse::<i32>().unwrap();
            let ny = y + dy.parse::<i32>().unwrap();
            return Some((nx, ny));
        } else if instruction.starts_with("b") {
            let words: Vec<&str> = instruction.split(" ").collect();

            dbg!("Trying", words[1], words[3]);
            let (x1, y1) = find(words[1], location, instructions, banlist).unwrap();
            let (x2, y2) = find(words[3], location, instructions, banlist).unwrap();
            let nx = x1 + (x2 - x1) / 2;
            let ny = y1 + (y2 - y1) / 2;
            return Some((nx, ny));
        } else {
            // at x,y
            let words: Vec<&str> = instruction.split(" ").collect();
            // dbg!(&words);
            let (x, y) = words[1].split_once(",").unwrap();
            return Some((x.parse::<i32>().unwrap(), y.parse::<i32>().unwrap()));
        }
    }

    return None;
}

pub fn run(input: &str) -> (String, String) {
    let mut instructions = HashMap::new();

    for line in input.lines() {
        let (location, guide) = line.split_once(" is ").unwrap();
        instructions.entry(location)
            .and_modify(|e: &mut Vec<&str>| e.push(guide))
            .or_insert(vec![guide]);
    }


    // let mut locations = HashMap::new();
    // let mut stack = vec!["X", "SHOVEL"];
    // let mut seen = HashSet::new();
    //
    // // let mut counter = 0;
    // while !stack.is_empty() {
    //     dbg!(&stack.len());
    //     let location = stack.pop().unwrap();
    //     dbg!(&stack.len());
    //
    //     // if locations.contains_key(&location) {
    //     //     continue;  // TODO needed?     
    //     // }
    //
    //     if seen.contains(&location) {
    //         continue;
    //     }
    //
    //     if !instructions.contains_key(&location) {
    //         dbg!(&location);
    //         seen.insert(location);
    //         continue;
    //     }
    //     let instruction = instructions.get(&location).unwrap();
    //
    //     if instruction.starts_with("+") || instruction.starts_with("-") {
    //         let words: Vec<&str> = instruction.split(" ").collect();
    //         let from = words[2];
    //         if seen.contains(&from) {
    //             continue;
    //         }
    //         if !locations.contains_key(&from) {
    //             // Can be same location as another point
    //             for (a, b) in &instructions {
    //                 if b.contains(*instruction) {
    //
    //                 }
    //             }
    //
    //             stack.push(location);
    //             stack.push(from);
    //             continue;
    //         }
    //
    //         let coords = words[0];
    //         let (dx, dy) = coords.split_once(",").unwrap();
    //         let (x, y) = locations.get(&from).unwrap(); 
    //         let nx = x + dx.parse::<i32>().unwrap();
    //         let ny = y + dy.parse::<i32>().unwrap();
    //         locations.insert(location, (nx, ny));
    //     } else if instruction.starts_with("b") {
    //         let words: Vec<&str> = instruction.split(" ").collect();
    //         let location1 = locations.get(words[1]);
    //         let location2 = locations.get(words[3]);
    //         if seen.contains(&words[1]) {
    //             continue;
    //         }
    //         if seen.contains(&words[3]) {
    //             continue;
    //         }
    //         if location1.is_none() && location2.is_none() {
    //             stack.push(location); 
    //         }
    //         if location1.is_none() {
    //             stack.push(words[1]);
    //         }
    //         if location2.is_none() {
    //             stack.push(words[3]);
    //         }
    //         if location1.is_none() || location2.is_none() {
    //             continue;
    //         }
    //         let (x1, y1) = location1.unwrap();
    //         let (x2, y2) = location2.unwrap();
    //         let nx = x1 + (x2 - x1) / 2;
    //         let ny = y1 + (y2 - y1) / 2;
    //         locations.insert(location, (nx, ny));
    //     } else {
    //         // at x,y
    //         let words: Vec<&str> = instruction.split(" ").collect();
    //         let (x, y) = words[1].split_once(",").unwrap();
    //         locations.insert(location, (x.parse::<i32>().unwrap(), y.parse::<i32>().unwrap()));
    //     }
    // }

    // dbg!(&locations);
    //
    // let (sx, sy) = locations.get("SHOVEL").unwrap();
    // let part1 = format!("{sx},{sy}");
    //
    // dbg!(&locations.get("TW").unwrap());
    // dbg!(&locations.get("VJVF").unwrap());
    //
    // let (xx, xy) = locations.get("X").unwrap();
    // let part2 = format!("{xx},{xy}");

    let mut banlist: HashSet<&str> = HashSet::new();

    // let (sx, sy) = find("SHOVEL", "", &instructions, &mut banlist).unwrap();
    // let part1 = format!("{sx},{sy}");
    let part1 = "".into(); 

    let (xx, xy) = find("X", "", &instructions, &mut banlist).unwrap();
    let part2 = format!("{xx},{xy}");
        
    (part1, part2)
    // (part1, "".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils;

    #[test]
    fn test_part1() {
        let (part1, _) = run("A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
");
        assert_eq!(part1, "10185,13797");
    }

    // #[test]
    // fn test_part2() {
    //     let (_, part2) = run("57");
    //     assert_eq!(part2, 193050);
    // }
    //
    // #[test]
    // fn test_real() {
    //     let input = utils::read_input(2026, 7);
    //     let (part1, part2) = run(&input);
    //
    //     assert_eq!(part1, "10599,11485");
    //     assert_eq!(part2, 284762202);
    // }
}
