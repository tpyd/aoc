use std::collections::HashSet;

fn fill_grid(grid: &mut Vec<Vec<char>>) {
    let mut grid_changed = true;

    while grid_changed {
        grid_changed = false;

        for y in 0..grid.len() {
            for x in 0..grid[0].len() {
                if grid[y][x] != '.' {
                    continue;
                }
                let changed = fill_cell(x, y, grid);
                if changed {
                    grid_changed = true;
                }
            }
        }
    }
}

fn fill_cell(x: usize, y: usize, grid: &mut Vec<Vec<char>>) -> bool {
    let left = grid.get(y).and_then(|row| row.get(x.wrapping_sub(1))).unwrap_or(&'#');
    let top = grid.get(y.wrapping_sub(1)).and_then(|row| row.get(x)).unwrap_or(&'#');
    let right = grid.get(y).and_then(|row| row.get(x+1)).unwrap_or(&'#');
    let bottom = grid.get(y+1).and_then(|row| row.get(x)).unwrap_or(&'#');

    // TODO pretty align and pretty sort, order from task: #, ., |, -, F, 7, L, J
    let new_char = match (left, top, right, bottom) {
        ('#', '#', _, _) => 'F',
        ('#', '-', _, _) => 'F',
        ('#', 'L', _, _) => 'F',
        ('#', 'J', _, _) => 'F',
        ('|', '#', _, _) => 'F',
        ('|', '-', _, _) => 'F',
        ('|', 'L', _, _) => 'F',
        ('|', 'J', _, _) => 'F',
        ('7', '#', _, _) => 'F',
        ('7', '-', _, _) => 'F',
        ('7', 'L', _, _) => 'F',
        ('7', 'J', _, _) => 'F',
        ('J', '#', _, _) => 'F',
        ('J', '-', _, _) => 'F',
        ('J', 'L', _, _) => 'F',
        ('J', 'J', _, _) => 'F',

        ('#', _, '#', _) => '|',
        ('#', _, '|', _) => '|',
        ('#', _, 'F', _) => '|',
        ('#', _, 'L', _) => '|',
        ('|', _, '#', _) => '|',
        ('|', _, '|', _) => '|',
        ('|', _, 'F', _) => '|',
        ('|', _, 'L', _) => '|',
        ('7', _, '#', _) => '|',
        ('7', _, '|', _) => '|',
        ('7', _, 'F', _) => '|',
        ('7', _, 'L', _) => '|',
        ('J', _, '#', _) => '|',
        ('J', _, '|', _) => '|',
        ('J', _, 'F', _) => '|',
        ('J', _, 'L', _) => '|',

        ('#', _, _, '#') => 'L',
        ('#', _, _, '-') => 'L',
        ('#', _, _, 'F') => 'L',
        ('#', _, _, '7') => 'L',
        ('|', _, _, '#') => 'L',
        ('|', _, _, '-') => 'L',
        ('|', _, _, 'F') => 'L',
        ('|', _, _, '7') => 'L',
        ('7', _, _, '#') => 'L',
        ('7', _, _, '-') => 'L',
        ('7', _, _, 'F') => 'L',
        ('7', _, _, '7') => 'L',
        ('J', _, _, '#') => 'L',
        ('J', _, _, '-') => 'L',
        ('J', _, _, 'F') => 'L',
        ('J', _, _, '7') => 'L',

        (_, '#', '#', _) => '7',
        (_, '#', '|', _) => '7',
        (_, '#', 'F', _) => '7',
        (_, '#', 'L', _) => '7',
        (_, '-', '#', _) => '7',
        (_, '-', '|', _) => '7',
        (_, '-', 'F', _) => '7',
        (_, '-', 'L', _) => '7',
        (_, 'L', '#', _) => '7',
        (_, 'L', '|', _) => '7',
        (_, 'L', 'F', _) => '7',
        (_, 'L', 'L', _) => '7',
        (_, 'J', '#', _) => '7',
        (_, 'J', '|', _) => '7',
        (_, 'J', 'F', _) => '7',
        (_, 'J', 'L', _) => '7',

        (_, '#', _, '#') => '-',
        (_, '#', _, '-') => '-',
        (_, '#', _, 'F') => '-',
        (_, '#', _, '7') => '-',
        (_, '-', _, '#') => '-',
        (_, '-', _, '-') => '-',
        (_, '-', _, 'F') => '-',
        (_, '-', _, '7') => '-',
        (_, 'L', _, '#') => '-',
        (_, 'L', _, '-') => '-',
        (_, 'L', _, 'F') => '-',
        (_, 'L', _, '7') => '-',
        (_, 'J', _, '#') => '-',
        (_, 'J', _, '-') => '-',
        (_, 'J', _, 'F') => '-',
        (_, 'J', _, '7') => '-',

        (_, _, '#', '#') => 'J',
        (_, _, '#', '-') => 'J',
        (_, _, '#', 'F') => 'J',
        (_, _, '#', '7') => 'J',
        (_, _, '|', '#') => 'J',
        (_, _, '|', '-') => 'J',
        (_, _, '|', 'F') => 'J',
        (_, _, '|', '7') => 'J',
        (_, _, 'F', '#') => 'J',
        (_, _, 'F', '-') => 'J',
        (_, _, 'F', 'F') => 'J',
        (_, _, 'F', '7') => 'J',
        (_, _, 'L', '#') => 'J',
        (_, _, 'L', '-') => 'J',
        (_, _, 'L', 'F') => 'J',
        (_, _, 'L', '7') => 'J',

        (_, '|', _, '|') => '|', 
        (_, '|', _, 'J') => '|', 
        (_, '|', _, 'L') => '|', 
        (_, 'F', _, '|') => '|', 
        (_, 'F', _, 'J') => '|', 
        (_, 'F', _, 'L') => '|', 
        (_, '7', _, '|') => '|', 
        (_, '7', _, 'J') => '|', 
        (_, '7', _, 'L') => '|', 

        ('-', _, '-', _) => '-',
        ('-', _, '7', _) => '-',
        ('-', _, 'J', _) => '-',
        ('F', _, '-', _) => '-',
        ('F', _, '7', _) => '-',
        ('F', _, 'J', _) => '-',
        ('L', _, '-', _) => '-',
        ('L', _, '7', _) => '-',
        ('L', _, 'J', _) => '-',

        (_, _, '-', '|') => 'F', 
        (_, _, '-', 'L') => 'F', 
        (_, _, '-', 'J') => 'F', 
        (_, _, '7', '|') => 'F', 
        (_, _, '7', 'L') => 'F', 
        (_, _, '7', 'J') => 'F', 
        (_, _, 'J', '|') => 'F', 
        (_, _, 'J', 'L') => 'F', 
        (_, _, 'J', 'J') => 'F', 

        ('-', _, _, '|') => '7', 
        ('-', _, _, 'L') => '7', 
        ('-', _, _, 'J') => '7', 
        ('F', _, _, '|') => '7', 
        ('F', _, _, 'L') => '7', 
        ('F', _, _, 'J') => '7', 
        ('L', _, _, '|') => '7', 
        ('L', _, _, 'L') => '7', 
        ('L', _, _, 'J') => '7', 

        (_, '|', '-', _) => 'L', 
        (_, '|', '7', _) => 'L', 
        (_, '|', 'J', _) => 'L', 
        (_, 'F', '-', _) => 'L', 
        (_, 'F', '7', _) => 'L', 
        (_, 'F', 'J', _) => 'L', 
        (_, '7', '-', _) => 'L', 
        (_, '7', '7', _) => 'L', 
        (_, '7', 'J', _) => 'L', 

        ('-', '|', _, _) => 'J', 
        ('-', 'F', _, _) => 'J', 
        ('-', '7', _, _) => 'J', 
        ('F', '|', _, _) => 'J', 
        ('F', 'F', _, _) => 'J', 
        ('F', '7', _, _) => 'J', 
        ('L', '|', _, _) => 'J', 
        ('L', 'F', _, _) => 'J', 
        ('L', '7', _, _) => 'J',

        _ => '.'
    };

    grid[y][x] = new_char;
    new_char != '.'
}

fn find_dot_group(x: usize, y: usize, grid: &mut Vec<Vec<char>>) -> (Vec<(usize, usize)>, Vec<(usize, usize)>) {
    // Find all dots
    let mut stack = vec![(x, y)];
    let mut dots = Vec::new();
    let mut edges = Vec::new();
    let mut visited: HashSet<(usize, usize)> = HashSet::new();

    while !stack.is_empty() {
        let (x, y) = stack.pop().unwrap();

        let left = grid.get(y).and_then(|row| row.get(x.wrapping_sub(1))).unwrap_or(&'#').clone();
        let top = grid.get(y.wrapping_sub(1)).and_then(|row| row.get(x)).unwrap_or(&'#').clone();
        let right = grid.get(y).and_then(|row| row.get(x+1)).unwrap_or(&'#').clone();
        let bottom = grid.get(y+1).and_then(|row| row.get(x)).unwrap_or(&'#').clone();

        if top == '.' {
            if !visited.contains(&(x, y-1)) {
                stack.push((x, y-1));
                dots.push((x, y-1));
                visited.insert((x, y-1));
            }
        }
        if bottom == '.' {
            if !visited.contains(&(x, y+1)) {
                stack.push((x, y+1));
                dots.push((x, y+1));
                visited.insert((x, y+1));
            }
        }
        if left == '.' {
            if !visited.contains(&(x-1, y)) {
                stack.push((x-1, y));
                dots.push((x-1, y));
                visited.insert((x-1, y));
            }
        }
        if right == '.' {
            if !visited.contains(&(x+1, y)) {
                stack.push((x+1, y));
                dots.push((x+1, y));
                visited.insert((x+1, y));
            }
        }

        if top == 'F' || top == '|' || top == '7' {
            let cord = (x, y-1);
            if !edges.contains(&cord) {
                edges.push(cord);
            }
        }
        if bottom == '|' || bottom == 'L' || bottom == 'J' {
            let cord = (x, y+1);
            if !edges.contains(&cord) {
                edges.push(cord);
            }
        }
        if left == '-' || left == 'F' || left == 'L' {
            let cord = (x-1, y);
            if !edges.contains(&cord) {
                edges.push(cord);
            }
        }
        if right == '-' || right == 'J' || right == '7' {
            let cord = (x+1, y);
            if !edges.contains(&cord) {
                edges.push(cord);
            }
        }
    }

    return (dots, edges);
}

fn edge_endings(edge: (usize, usize), grid: &mut Vec<Vec<char>>) -> Vec<(usize, usize)> {
    let mut visited = HashSet::new();
    let mut endings = Vec::new();

    let mut stack: Vec<(usize, usize)> = Vec::new();
    stack.push(edge);

    while !stack.is_empty() {
        let (x, y) = stack.pop().unwrap();
        let current_trace = grid[y][x];
        
        let ((n1x, n1y), (n2x, n2y)) = match current_trace {
            '-' => ((x.wrapping_sub(1), y), (x.wrapping_add(1), y)),
            '|' => ((x, y.wrapping_sub(1)), (x, y.wrapping_add(1))),
            'F' => ((x, y.wrapping_add(1)), (x.wrapping_add(1), y)),
            'L' => ((x, y.wrapping_sub(1)), (x.wrapping_add(1), y)),
            '7' => ((x.wrapping_sub(1), y), (x, y.wrapping_add(1))),
            'J' => ((x.wrapping_sub(1), y), (x, y.wrapping_sub(1))),
            _ => unreachable!()
        };

        let dir1 = (n1x, n1y);
        let dir2 = (n2x, n2y);
        let trace1 = grid[n1y][n1x];
        let trace2 = grid[n2y][n2x];

        if trace1 == '.' {
            endings.push(dir1);
        }
        if trace2 == '.' {
            endings.push(dir2);
        }

        if !visited.contains(&dir1) && trace1 != '.' {
            stack.push(dir1);
        }
        if !visited.contains(&dir2) && trace2 != '.' {
            stack.push(dir2);
        }

        visited.insert((x, y));
    }

    endings
}

fn fill_dot_group(dots: &Vec<(usize, usize)>, edges: &Vec<(usize, usize)>, grid: &mut Vec<Vec<char>>) {
    for edge in edges {
        let endings = edge_endings(*edge, grid);
        let mut iter = endings.iter();
        let ending1 = iter.next().unwrap();
        let ending2 = iter.next().unwrap();

        if !dots.contains(ending1) || !dots.contains(ending2) {
            continue;
        }

        let (e2x, e2y) = *ending2;
        grid[e2y][e2x] = '#';

        let (e1x, e1y) = *ending1;
        fill_cell(e1x, e1y, grid);

        grid[e2y][e2x] = '.';

        fill_grid(grid);

        let mut solved = true;
        for (dx, dy) in dots {
            if grid[*dy][*dx] == '.' {
                solved = false;
                break;
            }
        }

        if solved {
            return;
        }
    }
}

fn calculate_print_time(grid: &Vec<Vec<char>>) -> u64 {
    let mut print_time = 0;

    for y in 0..grid.len() {
        for x in 0..grid[0].len() {
            let trace = grid[y][x];

            if trace == '.' || trace == '#' {
                continue;
            }

            let base_print_time = match trace {
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,
                _ => unreachable!()
            };

            print_time += base_print_time * (1 + 1000 * x + y) as u64;
        }
    }

    print_time
}

pub fn run(input: &str) -> (u64, u64) {
    let mut grid: Vec<Vec<char>> = input
        .lines()
        .map(|line| line.chars().collect())
        .collect();

    fill_grid(&mut grid);

    let part1 = calculate_print_time(&grid);

    let mut dotgroups = Vec::new();
    let mut dots_visited = HashSet::new();

    'outer: loop {
        dotgroups.clear();
        dots_visited.clear();

        for y in 0..grid.len() {
            for x in 0..grid[0].len() {
                if grid[y][x] != '.' {
                    continue;
                }

                let (dots, edges) = find_dot_group(x, y, &mut grid);

                if dots_visited.is_empty() || !dots_visited.contains(dots.first().unwrap()) {
                    dots_visited.extend(dots.clone());
                    dotgroups.push((dots, edges));
                }
            }
        }

        for (dots, edges) in &dotgroups {
            fill_dot_group(&dots, &edges, &mut grid);
        }

        for y in 0..grid.len() {
            for x in 0..grid[0].len() {
                if grid[y][x] == '.' {
                    continue 'outer;
                }
            }
        }

        break;
    }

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
