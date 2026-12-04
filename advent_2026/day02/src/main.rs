use itertools::Itertools;
use std::{fs, println};

fn find_distance(sequence: &str, program: &str) -> usize {
    let mut total_distance = 0;
    let mut current_waypoint = 'r';
    for next_waypoint in program.chars() {
        let idx_curr = sequence.find(current_waypoint).unwrap();
        let idx_next = sequence.find(next_waypoint).unwrap();
        let distance = (idx_next + 5 - idx_curr) % 6 + 1; // mod 6 but with sign nonsense
        total_distance += distance;
        current_waypoint = next_waypoint;
    }
    return total_distance;
}
fn main() {
    let program = fs::read_to_string("input.txt").expect("Could not read file");
    let sequence = "roygbv";

    let total_part1 = find_distance(sequence, &program);

    let sorted: String = program
        .chars()
        .sorted_by_key(|&c| (6 - sequence.find(c).unwrap()) % 6)
        .collect();

    let total_part2 = find_distance(sequence, &sorted);

    println!("Part 1: total distance is {}", total_part1); // 3665
    println!("Part 2: total distance is {}", total_part2); // 6031
}
