use std::{collections::HashSet, iter};

fn ge(equations: &mut Vec<Vec<f32>>) {
    let mut locked_rows: Vec<usize> = Vec::new();
    let mut col_count = 0;

    for c in 0..equations[0].len()-1 {
        // println!("Currently at col {c}");
        let row_nums: Vec<usize> = equations
            .iter()
            .enumerate()
            .filter(|(_, row)| row[c] != 0.)
            .map(|(i, _)| i)
            // .filter(|i| !locked_rows.contains(&i))
            .collect();

        if row_nums.len() == 0 {
            panic!("You need to uncomment 'continue' and increment order_row");
            // continue;
        }

        let mut candidates = row_nums.iter().filter(|r| !locked_rows.contains(&r));
        let lead_exist = candidates.next();
        if lead_exist.is_none() {
            // println!("Skipping lead row {c}");
            // println!("--------------------");
            continue;
        }

        let lead_index = lead_exist.unwrap().clone();
        let lead = &equations[lead_index];
        let others: Vec<usize> = row_nums.iter().filter(|i| lead_index != **i).cloned().collect();
        // let lead = &equations[row_nums[0]].clone();
        // println!("Lead row: {}. Other rows to update: {:?}", lead_index, row_nums);

        // Normalize
        if lead[c] != 1. {
            let coef = lead[c];
            for col_index in c..equations[0].len() {
                equations[lead_index][col_index] /= coef;
            }
        }

        let lead = &equations[lead_index].clone();

        // Subtract other rows
        for followup_index in &others {
            let followup = &equations[*followup_index];
            let coef = followup[c];
            // dbg!(coef);

            for col_index in c..equations[0].len() {
                // if equations[*followup_index][col_index] == 0. {  // Maybe just skip this check
                //     continue;
                // }

                // println!("Updating index {}, column {}, with -= {} * {}", &followup_index, col_index, coef, &lead[col_index]);
                equations[*followup_index][col_index] -= coef * lead[col_index];
            }
        }

        // Reorder
        // println!("Swapping {} and {}", lead_index, col_count);
        equations.swap(lead_index, col_count);
        locked_rows.push(col_count);
        col_count += 1;

        // println!("Result:");
        // for x in &mut *equations {
        //     println!("{:?}", x);
        // }
        // println!("--------------------");
    }
}

pub fn run(input: &str) -> (String, String) {
    let mut unique = HashSet::new();

    for line in input.lines() {
        let words: Vec<&str> = line.split(' ').collect();
        unique.insert(words[0]);

        match words[2] {
            "at" => {},
            "between" => {
                unique.insert(words[3]);
                unique.insert(words[5]);
            },
            _ => {
                unique.insert(words[4]);
            }
        }
    }

    let mut locations: Vec<&str> = Vec::from_iter(unique);
    locations.sort(); 
    let row_len = locations.len() + 1;

    let mut xequations: Vec<Vec<f32>> = Vec::with_capacity(input.lines().count());
    let mut yequations: Vec<Vec<f32>> = Vec::with_capacity(input.lines().count());

    for line in input.lines() {
        let words: Vec<&str> = line.split(' ').collect();

        let location = words[0];
        let loc_index = locations.iter().position(|x| *x == location).unwrap();

        let mut xrow = Vec::from_iter(iter::repeat(0.).take(locations.len() + 1));
        xrow[loc_index] = 1.;
        let mut yrow = xrow.clone();

        match words[2] {
            "at" => {
                let coords = words[3];
                let (x, y) = coords.split_once(',').unwrap();

                xrow[row_len-1] = x.parse::<f32>().unwrap();
                yrow[row_len-1] = y.parse::<f32>().unwrap();
            },
            "between" => {
                let first = words[3];
                let second = words[5];

                let first_index = locations.iter().position(|x| *x == first).unwrap();
                let second_index = locations.iter().position(|x| *x == second).unwrap();

                xrow[loc_index] = 2.;
                yrow[loc_index] = 2.;

                xrow[first_index] = -1.;
                xrow[second_index] = -1.;

                yrow[first_index] = -1.;
                yrow[second_index] = -1.;
            },
            _ => {
                let relative_coords = words[2];
                let (x, y) = relative_coords.split_once(',').unwrap();
                
                let relative_to = words[4];
                let relative_index = locations.iter().position(|x| *x == relative_to).unwrap();
                
                xrow[relative_index] = -1.;
                yrow[relative_index] = -1.;

                xrow[row_len-1] = x.parse::<f32>().unwrap();
                yrow[row_len-1] = y.parse::<f32>().unwrap();
            }
        }

        xequations.push(xrow);
        yequations.push(yrow);
    }

    dbg!(&locations);

    // println!("Initial:");
    // for x in &xequations {
    //     println!("{:?}", x);
    // }
    // println!("--------------------");
    //
    // println!("Initial:");
    // for x in &yequations {
    //     println!("{:?}", x);
    // }
    // println!("--------------------");

    ge(&mut xequations);
    ge(&mut yequations);

    let shovel_index = locations.iter().position(|x| *x == "SHOVEL").unwrap();
    // println!("SHOVEL index: {}", shovel_index);
    let mut part1 = String::new();
    for row in &xequations {
        if row[shovel_index] != 0. {
            part1 += &row[row.len()-1].to_string().to_owned(); 
        }
    }

    part1 += ",";

    for row in &yequations {
        if row[shovel_index] != 0. {
            part1 += &row[row.len()-1].to_string().to_owned(); 
        }
    }

    // for x in &yequations {
    //     println!("{:?}", x);
    // }
    // println!("--------------------");

    let x_index = locations.iter().position(|x| *x == "X").unwrap();
    // println!("X index: {}", x_index);
    let mut part2 = String::new();
    for row in &xequations {
        if row[x_index] != 0. {
            part2 += &row[row.len()-1].to_string().to_owned(); 
        }
    }

    part2 += ",";

    for row in &yequations {
        if row[x_index] != 0. {
            part2 += &row[row.len()-1].to_string().to_owned(); 
        }
    }

    (part1.into(), part2.into())
}

/*
A = 10606
B = A + 17
C = D - 91
E = 10379
G = H
S = F + (C - F) / 2
F = 9960
D = E + (B - E) / 2

-------

2F/2 + (C-F)/2

(2F + C - F) / 2

F + C / 2

--------

A = 10606
B = A + 17
C = D - 91
E = 10379
G = H
S = (F + C) / 2
F = 9960
D = (E + B) / 2

---------

B - A = 17
C - D = -91
E = 10379
G - H = 0
S - 0.5*F - 0.5*C = 0
F = 9960
D - 0.5*E - 0.5*B = 0

--------

-A + B = 17
C - D = -91
E = 10379
G - H = 0
S - 0.5*F - 0.5*C = 0
F = 9960
D - 0.5*E - 0.5*B = 0

----------

-A + B                                             =    17
                 C - D                             =   -91
                             E                     = 10379
                                 G - H             =     0
           - 0.5*C                       S - 0.5*F =     0
                                                 F =  9960
   - 0.5*B           D - 0.5*E                     =     0
                                    
*/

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

    #[test]
    fn test_real() {
        let input = utils::read_input(2026, 7);
        let (part1, part2) = run(&input);

        assert_eq!(part1, "10599,11485");
        // assert_eq!(part2, 284762202);
    }
}
