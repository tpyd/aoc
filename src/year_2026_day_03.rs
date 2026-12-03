pub fn run(input: &str) -> (u32, u32) {
    let mut trees = Vec::new();
    let mut map: Vec<Vec<char>> = Vec::new();

    for (y, line) in input.lines().enumerate() {
        let mut row = Vec::new();
        for (x, char) in line.chars().enumerate() {
            if char == '#' {
                trees.push((x as i32, y as i32));
            }
            row.push(char);
        }
        map.push(row);
    }

    let width = map[0].len() as i32;
    let height = map.len() as i32;

    let mut part1 = 0;
    let mut part2 = 0;

    for (t1x, t1y) in &trees {
        for (t2x, t2y) in &trees {
            if t2y <= t1y || t2x < t1x {
                continue;
            }

            let dx = t2x - t1x;
            let dy = t2y - t1y;

            let t3x = t2x + dy;
            let t3y = t2y - dx;

            if t3x < 0 || t3x >= width || t3y < 0 || t3y >= height {
                continue;
            }

            if map[t3y as usize][t3x as usize] != '#' {
                continue;
            }

            let t4x = t1x + dy;
            let t4y = t1y - dx;

            if t4x < 0 || t4x >= width || t4y < 0 || t4y >= height {
                continue;
            }

            if map[t4y as usize][t4x as usize] != '#' {
                continue;
            }

            if t2y > t1y && t2x == t1x {
                part1 += 1;
            }

            part2 += 1;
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
        let (part1, _) = run("#...#
.....
.....
.....
#...#");
        assert_eq!(part1, 1);

        let (part1, _) = run(".#..#
.....
.....
.#..#
.....
");
        assert_eq!(part1, 1);

        let (part1, _) = run(".....
.....
.##..
.##..
.....
");
        assert_eq!(part1, 1);

        let (part1, _) = run("#.###
.##.#
##.##
.#.#.
.##.#
");
        assert_eq!(part1, 1);

        let (part1, _) = run("#..#
.##.
.##.
#..#
");
        assert_eq!(part1, 2);

        let (part1, _) = run("#...#
.....
..#.#
.....
#.#.#
");
        assert_eq!(part1, 2);

        let (part1, _) = run("#...#..
.......
..#...#
.......
#...#..
.......
..#...#
");
        assert_eq!(part1, 2);

        let (part1, _) = run(".##..
.##.#
.....
#.##.
..##.
");
        assert_eq!(part1, 2);

        let (part1, _) = run("#.#.#
.....
#.#.#
.....
#.#.#
");
        assert_eq!(part1, 5);

        let (part1, _) = run("#####
#####
#####
#####
#####
");
        assert_eq!(part1, 30);
    }

    #[test]
    fn test_part2() {
        let (_, part2) = run("#...#
.....
.....
.....
#...#
");
        assert_eq!(part2, 1);

        let (_, part2) = run(".#...
....#
.....
#....
...#.
");
        assert_eq!(part2, 1);

        let (_, part2) = run("..#..
.....
#...#
.....
..#..
");
        assert_eq!(part2, 1);

        let (_, part2) = run("....#..
.......
#......
.......
......#
.......
..#....
");
        assert_eq!(part2, 1);

        let (_, part2) = run("#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
");
        assert_eq!(part2, 6);

        let (_, part2) = run("..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
");
        assert_eq!(part2, 6);

        let (_, part2) = run("#.###
.##.#
##.##
.#.#.
.##.#
");
        assert_eq!(part2, 5);

        let (_, part2) = run("#######
#######
#######
#######
#######
#######
#######
");
        assert_eq!(part2, 196);
    }

    #[test]
    fn test_real() {
        let input = utils::read_input(2026, 3);
        let (part1, part2) = run(&input);

        assert_eq!(part1, 347);
        assert_eq!(part2, 1579);
    }
}
