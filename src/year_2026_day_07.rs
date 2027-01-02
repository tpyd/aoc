use std::collections::HashMap;

#[derive(Default)]
struct Equation {
    terms: Vec<(usize, f32)>,
    x: f32,
    y: f32,
}

impl Equation {
    fn add_term(&mut self, col: usize, coefficient: f32) {
        if let Some(i) = self.terms.iter().position(|&(c, _)| c == col) {
            self.terms[i].1 += coefficient;
            if self.terms[i].1 == 0. {
                self.terms.swap_remove(i);
            }
        } else if coefficient != 0. {
            self.terms.push((col, coefficient));
        }
    }

    fn eliminate(mut self, pivots: &mut [Option<Equation>]) {
        while let Some(i) = (0..self.terms.len()).max_by_key(|&i| self.terms[i].0) {
            let (col, factor) = self.terms.swap_remove(i);
            if let Some(pivot) = &pivots[col] {
                for &(other, coefficient) in &pivot.terms {
                    self.add_term(other, -factor * coefficient);
                }
                self.x -= factor * pivot.x;
                self.y -= factor * pivot.y;
            } else {
                for (_, coefficient) in &mut self.terms {
                    *coefficient /= factor;
                }
                self.x /= factor;
                self.y /= factor;
                pivots[col] = Some(self);
                return;
            }
        }
    }
}

fn parse_coords(coords: &str) -> (f32, f32) {
    let (x, y) = coords.split_once(',').unwrap();
    (x.parse().unwrap(), y.parse().unwrap())
}

pub fn run(input: &str) -> (String, String) {
    let mut locations = HashMap::from([("SHOVEL", 0), ("X", 1)]);
    let mut pivots = vec![None, None];

    for line in input.lines() {
        let mut index = |name| {
            *locations.entry(name).or_insert_with(|| {
                pivots.push(None);
                pivots.len() - 1
            })
        };

        let (name, rule) = line.split_once(" is ").unwrap();
        let location = index(name);
        let mut row = Equation::default();
        if let Some(coords) = rule.strip_prefix("at ") {
            row.add_term(location, 1.);
            (row.x, row.y) = parse_coords(coords);
        } else if let Some(pair) = rule.strip_prefix("between ") {
            let (a, b) = pair.split_once(" and ").unwrap();
            row.add_term(location, 2.);
            row.add_term(index(a), -1.);
            row.add_term(index(b), -1.);
        } else {
            let (offset, other) = rule.split_once(" from ").unwrap();
            row.add_term(location, 1.);
            row.add_term(index(other), -1.);
            (row.x, row.y) = parse_coords(offset);
        }
        row.eliminate(&mut pivots);
    }

    let shovel = pivots[0].as_ref().unwrap();
    let part1 = format!("{},{}", shovel.x, shovel.y);
    let part2 = pivots[1].as_ref().map_or_else(String::new, |x| {
        let factor = x.terms.first().map_or(0., |&(_, coefficient)| coefficient);
        format!("{},{}", x.x - factor * shovel.x, x.y - factor * shovel.y)
    });
    (part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils;

    #[test]
    fn test_part1() {
        let (part1, part2) = run("A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
");
        assert_eq!(part1, "10185,13797");
        assert_eq!(part2, "");
    }

    #[test]
    fn test_real() {
        let input = utils::read_input(2026, 7);
        let (part1, part2) = run(&input);

        assert_eq!(part1, "10599,11485");
        assert_eq!(part2, "14464,16258");
    }
}
