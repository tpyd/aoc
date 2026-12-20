use core::panic;
use std::{collections::{HashSet, VecDeque}, io::Write};

fn fill(x: usize, y: usize, grid: &mut Vec<Vec<char>>) -> bool {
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

    if (y == 15 && x == 94) || (y == 15 && x == 95)  {
        // dbg!(format!("set ({x}, {y}) to be {new_char}. left: {left}, top: {top}, right: {right}, bottom: {bottom}"));
        // dbg!(grid[y][x+1]);
        // dbg!(new_char, new_char != '.');
    }
    grid[y][x] = new_char;
    new_char != '.'
}

fn verify(grid: &Vec<Vec<char>>, dots: &[(usize, usize)]) -> bool {
    for (x, y) in dots {
        let left = grid.get(*y).and_then(|row| row.get(x.wrapping_sub(1))).unwrap_or(&'#').clone();
        let top = grid.get(y.wrapping_sub(1)).and_then(|row| row.get(*x)).unwrap_or(&'#').clone();
        let right = grid.get(*y).and_then(|row| row.get(x+1)).unwrap_or(&'#').clone();
        let bottom = grid.get(y+1).and_then(|row| row.get(*x)).unwrap_or(&'#').clone();

        let trace = grid[*y][*x];

        match trace {
            '|' => {
                if left == 'F' || left == 'L' || left == '-' {
                    return false;
                }
                if right == '-' || right == '7' || right == 'J' {
                    return false;
                }
                if top == '#' || top == '-' || top == 'J' || top == 'L' {
                    return false;
                }
                if bottom == '7' || bottom == '#' || bottom == '-' || bottom == 'F' {
                    return false;
                }
            },
            '-' => {
                if top == '|' || top == '7' || top == 'F' {
                    return false;
                }
                if bottom == '|' || bottom == 'J' || bottom == 'L' {
                    return false;
                }
                if left == '#' || left == '|' || left == '7' || left == 'J' {
                    return false;
                }
                if right == '#' || right == '|' || right == 'F' || right == 'L' {
                    return false;
                }
            },
            '#' => {
                if top == '|' || top == '7' || top == 'F' {
                    return false;
                }
                if bottom == '|' || bottom == 'J' || bottom == 'L' {
                    return false;
                }
                if left == 'F' || left == 'L' || left == '-' {
                    return false;
                }
                if right == '-' || right == '7' || right == 'J' {
                    return false;
                }
            }
            'J' => {
                if top == '#' || top == '-' || top == 'J' || top == 'L' {
                    return false;
                }
                if left == '#' || left == '|' || left == '7' || left == 'J' {
                    return false;
                }
                if bottom == '|' || bottom == 'J' || bottom == 'L' {
                    return false;
                }
                if right == '-' || right == '7' || right == 'J' {
                    return false;
                }
            }
            'L' => {
                if top == '#' || top == '-' || top == 'J' || top == 'L' {
                    return false;
                }
                if right == '#' || right == '|' || right == 'F' || right == 'L' {
                    return false;
                }
                if left == 'F' || left == 'L' || left == '-' {
                    return false;
                }
                if bottom == '|' || bottom == 'J' || bottom == 'L' {
                    return false;
                }
            }
            '7' => {
                if top == '|' || top == '7' || top == 'F' {
                    return false;
                }
                if right == '-' || right == '7' || right == 'J' {
                    return false;
                }
                if left == '#' || left == '|' || left == '7' || left == 'J' {
                    return false;
                }
                if bottom == '7' || bottom == '#' || bottom == '-' || bottom == 'F' {
                    return false;
                }
            },
            'F' => {
                if top == '|' || top == '7' || top == 'F' {
                    return false;
                }
                if left == 'F' || left == 'L' || left == '-' {
                    return false;
                }
                if right == '#' || right == '|' || right == 'F' || right == 'L' {
                    return false;
                }
                if bottom == '7' || bottom == '#' || bottom == '-' || bottom == 'F' {
                    return false;
                }
            }
            _ => {}
        }
    }

    true
}

fn validate(dots: &Vec<(usize, usize)>, grid: &mut Vec<Vec<char>>) -> bool {
    // let mut grid_copy = grid.clone();
    //
    // for ((x, y), trace) in dots.iter().zip(&new_traces) {
    //     grid_copy[*y][*x] = *trace; 
    // }

    let mut blocks = 0;
    for y in 0..grid.len() {
        for x in 0..grid[0].len() {
            if grid[y][x] == '#' {
                blocks += 1;
            }
        }
    }

    let visited_max = grid.len() * grid[0].len() - blocks;
    let mut visited = HashSet::with_capacity(visited_max);
    // let mut edge_visits = Vec::new();

    // if visited.contains(&(dot.0, dot.1)) {
    //     continue;
    // }
    // for edge in &edges {
    let mut stack: VecDeque<(usize, usize)> = VecDeque::new();
    for y in 0..grid.len() {
        if grid[y][0] != '#' {
            stack.push_back((0, y));  // Start at a point until we reach it again, follow it for a while
            break;
        }
    }
    // println!("Starting at {:?}", dots.first().unwrap());

    // let mut counter = 0;
    while !stack.is_empty() {
        // counter += 1;
        // if counter == 50 {
        //     break;
        // }
        // dbg!(&stack);
        // dbg!(&counter);
        let (x, y) = stack.pop_front().unwrap();
        let current_trace = grid[y][x];
        
        let ((n1x, n1y), (n2x, n2y)) = match current_trace {
            '-' => ((x.wrapping_sub(1), y), (x.wrapping_add(1), y)),
            '|' => ((x, y.wrapping_sub(1)), (x, y.wrapping_add(1))),
            'F' => ((x, y.wrapping_add(1)), (x.wrapping_add(1), y)),
            'L' => ((x, y.wrapping_sub(1)), (x.wrapping_add(1), y)),
            '7' => ((x.wrapping_sub(1), y), (x, y.wrapping_add(1))),
            'J' => ((x.wrapping_sub(1), y), (x, y.wrapping_sub(1))),
            _ => {
                let lines = grid.iter().map(|line| line.iter().collect::<String>());
                for line in lines {
                    println!("{line}");
                }
                dbg!(&current_trace, &x, &y);
                panic!();
            }
        };

        let xmax = grid[0].len() - 1;
        let ymax = grid.len() - 1;

        if n1x > xmax || n2x > xmax || n1y > ymax || n2y > ymax {
            dbg!("INVALID. OUT OF BOUNDS REACH");
            return false;
        }
        
        let dir1 = (n1x, n1y);
        let dir2 = (n2x, n2y);
        let trace1 = grid[n1y][n1x];
        let trace2 = grid[n2y][n2x];
        // println!("This is '{}' at ({}, {}). Neighbours is '{}' at ({}, {}) and '{}' at ({}, {})", current_trace, x, y, trace1, n1x, n1y, trace2, n2x, n2y);
        // dot loop is valid, but around is not

        // dbg!("CURRENTLY AT", &dots, current_trace, currentdir, trace1, dir1, trace2, dir2);

        // dir1 checks
        let matchestrace = match current_trace {
            '-' => {
                if trace1 != '-' && trace1 != 'F' && trace1 != 'L' {
                    return false; 
                }
                if trace2 != '-' && trace2 != 'J' && trace2 != '7' {
                    return false;
                }
                true
            },
            '|' => {
                if trace1 != '|' && trace1 != 'F' && trace1 != '7' {
                    return false;
                }
                if trace2 != '|' && trace2 != 'J' && trace2 != 'L' {
                    return false;
                }
                true
            },
            'F' => {
                if trace1 != '|' && trace1 != 'J' && trace1 != 'L' {
                    return false;
                }
                if trace2 != '-' && trace2 != 'J' && trace2 != '7' {
                    return false;
                }
                true
            },
            'L' => {
                if trace1 != '|' && trace1 != 'F' && trace1 != '7' {
                    return false;
                }
                if trace2 != '-' && trace2 != 'J' && trace2 != '7' {
                    return false;
                }
                true
            },
            '7' => {
                if trace1 != '-' && trace1 != 'F' && trace1 != 'L' {
                    return false; 
                }
                if trace2 != '|' && trace2 != 'J' && trace2 != 'L' {
                    return false;
                }
                true
            },
            'J' => {
                if trace1 != '-' && trace1 != 'F' && trace1 != 'L' {
                    return false; 
                }
                if trace2 != '|' && trace2 != 'F' && trace2 != '7' {
                    return false;
                }
                true
            },
            _ => true
        };

        if !matchestrace {
            return false;
        }

        // if !dots.contains(&(n1x, n1y)) {
        //     // Visited an edge
        //     edge_visits.push((n1x, n1y));
        //     continue;
        // }
        // if !dots.contains(&(n2x, n2y)) {
        //     // Visited an edge
        //     edge_visits.push((n2x, n2y));
        //     continue;
        // }

        // dbg!(&visited);
        // if visited.contains(&dir1) && visited.contains(&dir2) {
        //     // loop detected
        //     return false;
        // }
        if !visited.contains(&dir1) {
            stack.push_back(dir1);
        }
        if !visited.contains(&dir2) {
            stack.push_back(dir2);
        }

        visited.insert((x, y));  // TODO add check on this to prune more checking?
    }

    if visited.len() != grid.len() * grid[0].len() - blocks {
        // dbg!(format!("Didnt visit all. {} != {}", visited.len(), grid.len() * grid[0].len() - blocks));
        return false; 
    }

    // Verify all dots have been visited
    for (x, y) in dots {
        if !visited.contains(&(*x, *y)) {
            dbg!("All dots not visited");
            return false;
        }
    }

    // Verify all edges got visited
    // for e in edges {
    //     if !edge_visits.contains(&e) {
    //         dbg!("All edges not visiteed");
    //         return false;
    //     }
    // }

    true
}

fn filldotgroup(dots: Vec<(usize, usize)>, edges: Vec<(usize, usize)>, grid: &mut Vec<Vec<char>>) {
    let mut candidates: Vec<Vec<char>> = Vec::new();
    let candidate_len = dots.len();
    let initial_candidate = Vec::with_capacity(candidate_len);
    candidates.push(initial_candidate);
    dbg!(&dots.len());
    
    let mut grid_copy = grid.clone();

    let traces = vec!['-', '|', 'L', 'F', 'J', '7'];
    let valid_candidate;

    let mut verified = 0;
    let mut validated = 0;

    'outer: loop {
        let mut candidate = candidates.pop().unwrap();

        for (x, y) in &dots[candidate.len()..] {
            grid_copy[*y][*x] = '.';
        }

        for trace in &traces {
            candidate.push(*trace);

            // Fast prune invalid traces
            // Avoid allocation of a clone in inner functions
            for (trace, (x, y)) in candidate.iter().zip(&dots) {
                grid_copy[*y][*x] = *trace;
            }

            // let index = candidate.len() - 1;
            // let (x, y) = dots[index];
            // grid_copy[y][x] = candidate[index];

            let valid = verify(&grid_copy, &dots[..candidate.len()]);
            verified += 1;

            if valid && candidate.len() == dots.len() {
                let valid_solution = validate(&dots, &mut grid_copy);
                validated += 1;

                if valid_solution {
                    println!("Valid!");
                    valid_candidate = candidate;

                    break 'outer;
                }
            }

            if valid && candidate.len() < dots.len() {
                candidates.push(candidate.clone());
            }

            candidate.pop();
        }

        if verified % 10000 == 0 {
            println!("Verified {}", verified);
        }

        if validated % 1000 == 0 {
            println!("Validated {}", validated);
            validated += 1;
        }
    }

    for ((x, y), trace) in dots.iter().zip(&valid_candidate) {
        grid[*y][*x] = *trace;
    }
}

fn finddotgroup(x: usize, y: usize, grid: &mut Vec<Vec<char>>) -> (HashSet<(usize, usize)>, HashSet<(usize, usize)>) {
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

        // println!("Checking: ({}, {}).", x, y);
        // std::io::stdout().flush().unwrap();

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

        // dbg!(&dots, &dots.len());
        // dbg!(&dots.len());
        // dots = 17
    }

    // println!("Dot group size: {}", dots.len());
    let dotshs = HashSet::from_iter(dots);
    let edgeshs = HashSet::from_iter(edges);
    return (dotshs, edgeshs);
    // dbg!(&dots);
    // dbg!(&edges);
    // let mut gridcopy = grid.clone();
    // filldotgroup(dots.clone(), edges.clone(), &mut gridcopy);
    //
    // for (x, y) in &dots {
    //     grid[*y][*x] = gridcopy[*y][*x];
    // }
}


// START SMART

fn edge_endings(edge: (usize, usize), grid: &mut Vec<Vec<char>>) -> Vec<(usize, usize)> {
    let mut visited = HashSet::new();
    let mut stack: VecDeque<(usize, usize)> = VecDeque::new();
    stack.push_back(edge);

    let mut endings = Vec::new();

    let xmax = grid[0].len() - 1;
    let ymax = grid.len() - 1;

    while !stack.is_empty() {
        let (x, y) = stack.pop_front().unwrap();
        let current_trace = grid[y][x];
        
        let ((n1x, n1y), (n2x, n2y)) = match current_trace {
            '-' => ((x.wrapping_sub(1), y), (x.wrapping_add(1), y)),
            '|' => ((x, y.wrapping_sub(1)), (x, y.wrapping_add(1))),
            'F' => ((x, y.wrapping_add(1)), (x.wrapping_add(1), y)),
            'L' => ((x, y.wrapping_sub(1)), (x.wrapping_add(1), y)),
            '7' => ((x.wrapping_sub(1), y), (x, y.wrapping_add(1))),
            'J' => ((x.wrapping_sub(1), y), (x, y.wrapping_sub(1))),
            _ => {
                let lines = grid.iter().map(|line| line.iter().collect::<String>());
                for line in lines {
                    println!("{line}");
                }
                dbg!(&current_trace, &x, &y);
                panic!();
            }
        };

        if n1x > xmax || n2x > xmax || n1y > ymax || n2y > ymax {
            panic!("INVALID. OUT OF BOUNDS REACH");
        }
        
        let dir1 = (n1x, n1y);
        let dir2= (n2x, n2y);
        let trace1 = grid[n1y][n1x];
        let trace2 = grid[n2y][n2x];

        if trace1 == '.' {
            endings.push(dir1);
        }
        if trace2 == '.' {
            endings.push(dir2);
        }
        // println!("This is '{}' at ({}, {}). Neighbours is '{}' at ({}, {}) and '{}' at ({}, {})", current_trace, x, y, trace1, n1x, n1y, trace2, n2x, n2y);
        if !visited.contains(&dir1) && trace1 != '.' {
            stack.push_back(dir1);
        }
        if !visited.contains(&dir2) && trace2 != '.' {
            stack.push_back(dir2);
        }

        visited.insert((x, y));
    }

    endings
}

fn solvedotgroup(dots: &Vec<(usize, usize)>, edges: &Vec<(usize, usize)>, grid: &mut Vec<Vec<char>>) {
    for edge in edges {
        // Find where this edge has its two holes
        let endings = edge_endings(*edge, grid);
        let mut iter = endings.iter();
        let ending1 = iter.next().unwrap();
        let ending2 = iter.next().unwrap();

        // Check that both endings are in the same dot group
        if !dots.contains(ending1) || !dots.contains(ending2) {
            return;
        }

        // If yes, connecting these will make a loop shorter than whats allowed. Temporary close one of them
        let (e2x, e2y) = *ending2;
        grid[e2y][e2x] = '#';

        // Try to fill the other edge
        let (e1x, e1y) = *ending1;
        fill(e1x, e1y, grid);

        // Remove temporary block
        grid[e2y][e2x] = '.';

        // Apply part 1 again
        let mut grid_changed = true;
        while grid_changed {
            grid_changed = false;

            for y in 0..grid.len() {
                for x in 0..grid[0].len() {
                    if grid[y][x] != '.' {
                        continue;
                    }
                    let changed = fill(x, y, grid);
                    if changed {
                        grid_changed = true;
                    }
                }
            }
        }

        // Check if dot group is solved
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

pub fn run(input: &str) -> (u64, u64) {
    // let grid: Vec<Vec<char>> = Vec::new();

    let mut grid: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();

    let mut grid_changed = true;

    // dbg!(&grid);

    let mut counter = 0;
    //
    // let lines = grid.iter().map(|line| line.iter().collect::<String>());
    // for line in lines {
    //     println!("{line}");
    // }
    // println!("-----------------");

    while grid_changed {
        // counter += 1;
        // if counter == 10 {
        //     break; 
        // }
        grid_changed = false;

        for y in 0..grid.len() {
            for x in 0..grid[0].len() {
                if grid[y][x] != '.' {
                    continue;
                }
                let changed = fill(x, y, &mut grid);
                if changed {
                    grid_changed = true;
                }
            }
        }

        // let lines = grid.iter().map(|line| line.iter().collect::<String>());
        // for line in lines {
        //     println!("{line}");
        // }
        // println!("-----------------");
    }

    // let lines = grid.iter().map(|line| line.iter().collect::<String>());
    // for line in lines {
    //     println!("{line}");
    // }
    // println!("-----------------");

    // dbg!(&grid);

    // verify(&grid);

    let mut part1 = 0;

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

            part1 += base_print_time * (1 + 1000 * x + y) as u64;
        }
    }


    // ------------------------
    // Smarter stuff, trying to fill in non-loops
    let mut dotgroups: Vec<(Vec<(usize, usize)>, Vec<(usize, usize)>)> = Vec::new();
    'outer: loop {
        dotgroups.clear();
        let mut dotgroups = Vec::new();
        for y in 0..grid.len() {
            for x in 0..grid[0].len() {
                if grid[y][x] != '.' {
                    continue;
                }

                let (dots, edges) = finddotgroup(x, y, &mut grid);
                if !dotgroups.contains(&(dots.clone(), edges.clone())) {
                    dotgroups.push((dots, edges));
                }
            }
        }

        // dbg!(dotgroups.len());

        for (dots, edges) in &dotgroups {
            let dotsvec: Vec<(usize, usize)> = dots.iter().cloned().collect();
            let edgesvec = edges.iter().cloned().collect();
            solvedotgroup(&dotsvec, &edgesvec, &mut grid);
        }

        // println!("----------------------------------");
        // let lines = grid.iter().map(|line| line.iter().collect::<String>());
        // for line in lines {
        //     println!("{line}");
        // }

        for y in 0..grid.len() {
            for x in 0..grid[0].len() {
                if grid[y][x] == '.' {
                    continue 'outer;
                }
            }
        }

        break;
    }

    // println!("----------------------------------");
    // let lines = grid.iter().map(|line| line.iter().collect::<String>());
    // for line in lines {
    //     println!("{line}");
    // }

    // ------------------------
    // Brute force rest
    // dbg!("ASDASDASDAS");
    // let mut dots = Vec::new();
    // 'outer: for y in 0..grid.len() {
    //     for x in 0..grid[0].len() {
    //         if grid[y][x] != '.' {
    //             continue;
    //         }
    //
    //         dots.push((x, y));
    //         // println!("Found dot at ({x}, {y}), finding dot group");
    //         // finddotgroup(x, y, &mut grid);
    //         // break 'outer;
    //     }
    // }
    //
    // if dots.len() > 0 {
    //     filldotgroup(dots, Vec::new(), &mut grid);
    // }
    // ------------------------

    let mut part2 = 0;

    for y in 0..grid.len() {
        for x in 0..grid[0].len() {
            let trace = grid[y][x];

            if trace == '#' {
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

            let this_print_time = base_print_time * (1 + 1000 * x + y) as u64;
            part2 += this_print_time;

            // println!("Trace: '{}' base print time: {} at location ({}, {}) total: {}", trace, base_print_time, x, y, this_print_time);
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
