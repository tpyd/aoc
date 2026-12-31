const UP: u8 = 1;
const RIGHT: u8 = 2;
const DOWN: u8 = 4;
const LEFT: u8 = 8;
const ALL: u8 = UP | RIGHT | DOWN | LEFT;

const BLOCK: u8 = 0;
const DOT: u8 = 1 << 4;

const VERTICAL: u8 = UP | DOWN;
const HORIZONTAL: u8 = LEFT | RIGHT;
const DOWN_RIGHT: u8 = DOWN | RIGHT;
const DOWN_LEFT: u8 = DOWN | LEFT;
const UP_RIGHT: u8 = UP | RIGHT;
const UP_LEFT: u8 = UP | LEFT;

fn parse_tile(tile: u8) -> u8 {
    match tile {
        b'#' => BLOCK,
        b'.' => DOT,
        b'|' => VERTICAL,
        b'-' => HORIZONTAL,
        b'F' => DOWN_RIGHT,
        b'7' => DOWN_LEFT,
        b'L' => UP_RIGHT,
        b'J' => UP_LEFT,
        _ => unreachable!(),
    }
}

fn other_end(mut x: usize, mut y: usize, mut direction: u8, grid: &[Vec<u8>]) -> (usize, usize) {
    loop {
        let back;
        (x, y, back) = match direction {
            UP    => (x, y - 1, DOWN),
            RIGHT => (x + 1, y, LEFT),
            DOWN  => (x, y + 1, UP),
            LEFT  => (x - 1, y, RIGHT),
            _ => unreachable!(),
        };

        if grid[y][x] == DOT {
            return (x, y);
        }

        direction = grid[y][x] & !back;
    }
}

fn fill_cell(x: usize, y: usize, grid: &mut [Vec<u8>], avoid_loops: bool) -> bool {
    let mut required = 0u8;
    let mut blocked = 0u8;

    let neighbors = [
        (x                , y.wrapping_sub(1), UP   , DOWN ),
        (x + 1            , y                , RIGHT, LEFT ),
        (x                , y + 1            , DOWN , UP   ),
        (x.wrapping_sub(1), y                , LEFT , RIGHT),
    ];

    for (nx, ny, direction, opposite) in neighbors {
        let neighbor = grid
            .get(ny)
            .and_then(|row| row.get(nx))
            .copied()
            .unwrap_or(BLOCK);

        if neighbor == DOT {
            continue;
        }

        if neighbor & opposite != 0 {
            required |= direction;
        } else {
            blocked |= direction;
        }
    }

    if avoid_loops && required.count_ones() == 1 && blocked.count_ones() == 1 {
        let end = other_end(x, y, required, grid);
        for (nx, ny, direction, _) in neighbors {
            if (nx, ny) == end {
                blocked |= direction;
            }
        }
    }

    let mask = if blocked.count_ones() == 2 {
        ALL ^ blocked
    } else if required.count_ones() == 2 {
        required
    } else {
        return false;
    };

    grid[y][x] = mask;

    true
}

fn fill_grid(grid: &mut [Vec<u8>], avoid_loops: bool) {
    loop {
        let mut changed = false;

        for y in 0..grid.len() {
            for x in 0..grid[0].len() {
                if grid[y][x] == DOT {
                    changed |= fill_cell(x, y, grid, avoid_loops);
                }
            }
        }

        if !changed {
            break;
        }
    }
}

fn calculate_print_time(grid: &[Vec<u8>]) -> u64 {
    let mut print_time = 0;

    for y in 0..grid.len() {
        for x in 0..grid[0].len() {
            let base_print_time = match grid[y][x] {
                BLOCK | DOT => continue,
                VERTICAL => 2,
                HORIZONTAL => 3,
                DOWN_RIGHT => 5,
                DOWN_LEFT => 7,
                UP_RIGHT => 11,
                UP_LEFT => 13,
                _ => unreachable!(),
            };

            print_time += base_print_time * (1 + 1000 * x + y) as u64;
        }
    }

    print_time
}

pub fn run(input: &str) -> (u64, u64) {
    let mut grid: Vec<Vec<u8>> = input
        .lines()
        .map(|line| line.bytes().map(parse_tile).collect())
        .collect();

    fill_grid(&mut grid, false);
    let part1 = calculate_print_time(&grid);

    fill_grid(&mut grid, true);
    let part2 = calculate_print_time(&grid);

    (part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils;

    #[test]
    fn test_part1() {
        let (part1, _) = run("F.7
|#|
L-J
");
        assert_eq!(part1, 50104);


        let (part1, _) = run("...#..
......
F...F.
L..7..
......
...#..
");
        assert_eq!(part1, 290521);

        let (part1, _) = run("..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
");
        assert_eq!(part1, 1853455);
    }

    #[test]
    fn test_part2() {
        let (_, part2) = run("...#..
......
F...F.
L..7..
......
...#..
");
        assert_eq!(part2, 662985);

        let (_, part2) = run("..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
");
        assert_eq!(part2, 2663193);
    }

    #[test]
    fn test_real() {
        let input = utils::read_input(2026, 9);
        let (part1, part2) = run(&input);

        assert_eq!(part1, 8203509161);
        assert_eq!(part2, 8815062721);
    }
}
