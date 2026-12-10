use std::{collections::HashMap, fs, println};

use itertools::iproduct;

type Pos = (usize, usize);

/// Find coordinates of the existing connections
fn find_connections(grid: &[Vec<char>], (r, c): Pos) -> Vec<Pos> {
    let ch = grid[r][c];
    let mut out = Vec::new();
    if "|LJ".contains(ch) && r > 0 {
        out.push((r - 1, c));
    }
    if "|7F".contains(ch) && r + 1 < grid.len() {
        out.push((r + 1, c));
    }
    if "-J7".contains(ch) && c > 0 {
        out.push((r, c - 1));
    }
    if "-LF".contains(ch) && c + 1 < grid[0].len() {
        out.push((r, c + 1));
    }
    return out;
}

/// Find coordinates of the surrounding cells
fn neighbours(grid: &[Vec<char>], (r, c): Pos) -> Vec<Pos> {
    let mut out = Vec::new();
    if r > 0 {
        out.push((r - 1, c));
    }
    if r + 1 < grid.len() {
        out.push((r + 1, c));
    }
    if c > 0 {
        out.push((r, c - 1));
    }
    if c + 1 < grid[0].len() {
        out.push((r, c + 1));
    }
    out
}

/// Find pairs of dead ends (on single track) by walking from one end to the other.
fn find_end_pairs(grid: &[Vec<char>]) -> Vec<(Pos, Pos)> {
    let mut pairs: Vec<(Pos, Pos)> = Vec::new();
    for start in iproduct!(0..grid.len(), 0..grid[0].len()) {
        let is_open_end = find_connections(grid, start)
            .iter()
            .any(|&(r, c)| grid[r][c] == '.');
        if !is_open_end || pairs.iter().any(|p| p.1 == start) {
            // Skip any we already know about (or any that aren't open ends)
            continue;
        }
        // Step along the grid until we find another end
        let (mut prev, mut cur) = (start, start);
        while let Some(next) = find_connections(grid, cur)
            .into_iter()
            .find(|&(r, c)| (r, c) != prev && grid[r][c] != '.')
        {
            (prev, cur) = (cur, next);
        }
        pairs.push((start, cur));
    }
    pairs
}

/// Identifies what shapes a specific trace could become
fn find_candidates(grid: &mut [Vec<char>], pairs: &[(Pos, Pos)], (r, c): Pos) -> Vec<char> {
    let pointing_here: Vec<Pos> = neighbours(grid, (r, c))
        .into_iter()
        .filter(|&n| find_connections(grid, n).contains(&(r, c)))
        .collect();
    let mut fits = Vec::new();
    for shape in "|-LJ7F".chars() {
        grid[r][c] = shape;
        let cells = find_connections(grid, (r, c));
        grid[r][c] = '.';
        if cells.len() != 2 {
            // Fewer than 2 cells means the shape points off the grid which isn't allowed
            continue;
        }
        let (a, b) = (cells[0], cells[1]);
        let joins_ok = cells
            .iter()
            .all(|&(nr, nc)| grid[nr][nc] == '.' || pointing_here.contains(&(nr, nc)));
        let uses_all = pointing_here.iter().all(|n| cells.contains(n));
        // Joining a chain's two ends is only allowed when it's the last pair
        let closes_chain = pairs.len() > 1 && (pairs.contains(&(a, b)) || pairs.contains(&(b, a)));
        if joins_ok && uses_all && !closes_chain {
            fits.push(shape);
        }
    }
    fits
}

/// Fill every forced cell, then guess a new cell and backtrack if the recursive solve fails.
fn solve(mut grid: Vec<Vec<char>>) -> Option<Vec<Vec<char>>> {
    loop {
        let prev_grid = grid.clone();
        let mut pairs = find_end_pairs(&grid);
        for (r, c) in iproduct!(0..grid.len(), 0..grid[0].len()) {
            if grid[r][c] != '.' {
                continue;
            }
            let options = find_candidates(&mut grid, &pairs, (r, c));
            if options.is_empty() {
                // No solution, backtrack.
                return None;
            }
            if options.len() == 1 {
                grid[r][c] = options[0];
                // Filling joins chains, so the ends have moved.
                pairs = find_end_pairs(&grid);
            }
        }
        if grid == prev_grid {
            break;
        }
    }

    let pairs = find_end_pairs(&grid);
    let dots: Vec<Pos> = iproduct!(0..grid.len(), 0..grid[0].len())
        .filter(|&(r, c)| grid[r][c] == '.')
        .collect();
    if dots.is_empty() {
        // Found a solution
        return Some(grid);
    }
    let (r, c) = dots
        .into_iter()
        .min_by_key(|&cell| find_candidates(&mut grid, &pairs, cell).len())
        .unwrap();
    // Guess one, then recurse
    for candidate in find_candidates(&mut grid, &pairs, (r, c)) {
        let mut guess = grid.clone();
        guess[r][c] = candidate;
        if let Some(solved) = solve(guess) {
            return Some(solved);
        }
    }
    None
}

fn calculate_time(grid: &[Vec<char>]) -> usize {
    let costs = HashMap::from([
        ('|', 2),
        ('-', 3),
        ('F', 5),
        ('7', 7),
        ('L', 11),
        ('J', 13),
        ('#', 0),
        ('.', 0),
    ]);
    iproduct!(0..grid.len(), 0..grid[0].len())
        .map(|(r, c)| costs[&grid[r][c]] * (1 + r + (c * 1000)))
        .sum()
}

fn main() {
    let contents = fs::read_to_string("input.txt").expect("Could not read file");
    let mut grid: Vec<Vec<char>> = contents.lines().map(|l| l.chars().collect()).collect();
    let height = grid.len();
    let width = grid[0].len();

    loop {
        let prev = grid.clone();
        for (r, c) in iproduct!(0..height, 0..width) {
            if grid[r][c] != '.' {
                continue;
            }
            let candidates = find_candidates(&mut grid, &[], (r, c));
            if candidates.len() == 1 {
                grid[r][c] = candidates[0];
            }
        }
        if grid == prev {
            break;
        }
    }

    let completed_grid = solve(grid.clone()).expect("no single circuit found");

    println!("Part 1: print time is {}", calculate_time(&grid));
    println!("Part 2: print time is {}", calculate_time(&completed_grid));
}
