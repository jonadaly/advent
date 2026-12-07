use itertools::iproduct;
use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs, println,
};

use num_complex::Complex;

fn bfs_distances(graph: &HashMap<usize, HashSet<usize>>, start: usize) -> HashMap<usize, usize> {
    let mut distance = HashMap::from([(start, 0)]);
    let mut queue = VecDeque::from([start]);
    while let Some(pos) = queue.pop_front() {
        let d = distance[&pos];
        for &next in &graph[&pos] {
            if !distance.contains_key(&next) {
                distance.insert(next, d + 1);
                queue.push_back(next);
            }
        }
    }
    distance
}

fn calculate_grid_coords(
    graph: &HashMap<usize, HashSet<usize>>,
    a: usize,
    b: usize,
    w: i64,
) -> HashMap<usize, Complex<i64>> {
    let dists_a = bfs_distances(graph, a);
    let dists_b = bfs_distances(graph, b);
    // Can solve from distances to corners using simultaneous equations.
    // Assuming a at (0,0) and b at (w,0): p = x + y and q = (w - x) + y
    graph
        .keys()
        .map(|&n| {
            let (p, q) = (dists_a[&n] as i64, dists_b[&n] as i64);
            (n, Complex::new((p + w - q) / 2, (p + q - w) / 2))
        })
        .collect()
}

fn main() {
    let contents = fs::read_to_string("input.txt").expect("Could not read file");
    let connections: HashMap<usize, Vec<usize>> = contents
        .lines()
        .map(|l| {
            let (key, values) = l.split_once("-").unwrap();
            let values: Vec<usize> = values.split(",").map(|v| v.parse().unwrap()).collect();
            (key.parse().unwrap(), values)
        })
        .collect();

    let mut graph: HashMap<usize, HashSet<usize>> = HashMap::new();
    for (&a, bs) in &connections {
        for &b in bs {
            graph.entry(a).or_default().insert(b);
            graph.entry(b).or_default().insert(a);
        }
    }

    let corners: Vec<usize> = graph
        .iter()
        .filter(|(_, neighbours)| neighbours.len() == 2)
        .map(|(&pos, _)| pos)
        .collect();

    // There's a neater way to do this using the coords from part 2, but variety is always good.
    let distances_corner_1 = bfs_distances(&graph, corners[0]);
    let distances_corner_2 = bfs_distances(&graph, corners[1]);
    let distances_corner_3 = bfs_distances(&graph, corners[2]);
    let distances_corner_4 = bfs_distances(&graph, corners[3]);
    let middle = graph
        .keys()
        .find(|n| {
            distances_corner_1[n] == distances_corner_2[n]
                && distances_corner_1[n] == distances_corner_3[n]
                && distances_corner_1[n] == distances_corner_4[n]
        })
        .unwrap();

    println!("Part 1: middle node is {}", middle); // 1196

    let known_coords = [
        (1, Complex::new(47, 30)),
        (2, Complex::new(29, 59)),
        (3, Complex::new(56, 35)),
    ];

    // Points can have 8 orientations (4 rotations, each with a flip) so need to iterate to find right ones.
    // So try each pair and check they are consistent with known_coords.
    for (&a, &b) in iproduct!(&corners, &corners) {
        let width = bfs_distances(&graph, a)[&b] as i64;
        let grid = calculate_grid_coords(&graph, a, b, width);
        let offset = known_coords[0].1 - grid[&known_coords[0].0];
        if known_coords
            .iter()
            .all(|&(id, pos)| grid[&id] + offset == pos)
        {
            let part2_loc = grid[&2026] + offset;
            println!("Part 2: node 2026 is at {},{}", part2_loc.re, part2_loc.im) // (46,40)
        }
    }
}
