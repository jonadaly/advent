use std::{fs, println};

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};

use itertools::iproduct;

type Pos = (usize, usize);

fn step((r, c): Pos, dir: char) -> Pos {
    match dir {
        'U' => (r - 1, c),
        'D' => (r + 1, c),
        'L' => (r, c - 1),
        _ => (r, c + 1),
    }
}

/// Steps from every cell to its nearest S
fn dist_to_s(grid: &[Vec<char>]) -> Vec<Vec<usize>> {
    let mut dist = vec![vec![usize::MAX; grid[0].len()]; grid.len()];
    let mut queue = VecDeque::new();
    for (r, c) in iproduct!(0..grid.len(), 0..grid[0].len()) {
        if grid[r][c] == 'S' {
            dist[r][c] = 0;
            queue.push_back((r, c));
        }
    }
    while !queue.is_empty() {
        let (r, c) = queue.pop_front().unwrap();
        let neighbours = [(r - 1, c), (r + 1, c), (r, c - 1), (r, c + 1)];
        for (nr, nc) in neighbours {
            if grid[nr][nc] != '#' && dist[nr][nc] == usize::MAX {
                dist[nr][nc] = dist[r][c] + 1;
                queue.push_back((nr, nc));
            }
        }
    }
    dist
}

/// Move all robots in the same direction each step until they're all on an S at once.
/// A* search: the furthest any single robot is from an S is a lower bound on the steps left.
fn astar_together(grid: &[Vec<char>], starts: Vec<Pos>) -> usize {
    let dist = dist_to_s(grid);
    let heuristic = |robots: &Vec<Pos>| robots.iter().map(|&(r, c)| dist[r][c]).max().unwrap();

    let mut best = HashMap::new();
    best.insert(starts.clone(), 0);

    let mut heap = BinaryHeap::new();
    heap.push(Reverse((heuristic(&starts), 0, starts)));

    while !heap.is_empty() {
        let Reverse((_, d, robots)) = heap.pop().unwrap();
        if heuristic(&robots) == 0 {
            return d;
        }
        if best[&robots] < d {
            // Already reached this state in fewer steps
            continue;
        }
        for dir in ['U', 'D', 'L', 'R'] {
            let mut next = Vec::new();
            for &robot in &robots {
                let (nr, nc) = step(robot, dir);
                if grid[nr][nc] == '#' {
                    next.push(robot);
                } else {
                    next.push((nr, nc));
                }
            }
            let is_better = match best.get(&next) {
                Some(&old) => d + 1 < old,
                None => true,
            };
            if is_better {
                best.insert(next.clone(), d + 1);
                heap.push(Reverse((d + 1 + heuristic(&next), d + 1, next)));
            }
        }
    }
    panic!("no solution");
}

fn main() {
    let contents = fs::read_to_string("input.txt").expect("Could not read file");
    let regions: Vec<Vec<Vec<char>>> = contents
        .trim_end()
        .split("\n\n")
        .map(|block| block.lines().map(|l| l.chars().collect()).collect())
        .collect();

    let mut product_p1 = 1;
    let mut product_p2 = 1;
    for region in regions {
        let mut region_total_p1 = 0;
        let robot_starting_positions: Vec<Pos> = iproduct!(0..region.len(), 0..region[0].len())
            .filter(|&(r, c)| region[r][c] == '@')
            .collect();
        for robot in &robot_starting_positions {
            let path_length = astar_together(&region, vec![*robot]);
            region_total_p1 += path_length;
        }
        product_p1 *= region_total_p1;

        let region_total_p2 = astar_together(&region, robot_starting_positions);
        product_p2 *= region_total_p2;
    }
    println!("Part 1: product is {}", product_p1);
    println!("Part 2: product is {}", product_p2);
}
