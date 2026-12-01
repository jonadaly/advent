use std::{collections::HashMap, fs, println};

fn main() {
    let contents = fs::read_to_string("input.txt").expect("Could not read file");
    let mut counts: HashMap<i32, i32> = HashMap::new();
    for i in contents.lines().map(|x| x.parse::<i32>().unwrap()) {
        *counts.entry(i).or_insert(0) += 1;
    }
    let mut ids: Vec<i32> = counts.keys().copied().collect();
    ids.sort_by_key(|i| counts[i]);
    let length = ids.len();
    let product1 = ids[length - 1] * ids[length - 2] * ids[length - 3];
    let product2 = ids[0] * ids[1] * ids[2];
    println!("Part 1: product is {}", product1); // 228101132
    println!("Part 2: product is {}", product2); // 82294380
}
