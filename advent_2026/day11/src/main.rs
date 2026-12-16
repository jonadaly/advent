use std::fs;

enum Op {
    Add(i64),
    Sub(i64),
}

enum Predicate {
    Always,
    Lt(i64),
    Gt(i64),
}

struct Instruction {
    op: Op,
    predicate: Predicate,
}

fn parse(line: &str) -> Instruction {
    let tokens: Vec<&str> = line.split_whitespace().collect();
    let op = match (tokens[2], tokens[3]) {
        ("acc", "+") => Op::Add(tokens[4].parse().unwrap()),
        (n, "-") if tokens[4] == "acc" => Op::Sub(n.parse().unwrap()),
        _ => panic!("unknown op: {line}"),
    };
    let predicate = match tokens.get(5..) {
        Some(["if", "acc", "<", m]) => Predicate::Lt(m.parse().unwrap()),
        Some(["if", "acc", ">", m]) => Predicate::Gt(m.parse().unwrap()),
        Some([]) => Predicate::Always,
        _ => panic!("unknown condition: {line}"),
    };
    Instruction { op, predicate }
}

fn find_output(instructions: &[Instruction], mut acc: i64) -> i64 {
    for ins in instructions {
        let applies = match ins.predicate {
            Predicate::Always => true,
            Predicate::Lt(m) => acc < m,
            Predicate::Gt(m) => acc > m,
        };
        if applies {
            acc = match ins.op {
                Op::Add(n) => acc + n,
                Op::Sub(n) => n - acc,
            };
        }
    }
    acc
}

type Range = (i64, i64);

/// Given two ranges, return a single range if they overlap or None if they don't
fn intersect((a, b): Range, (c, d): Range) -> Option<Range> {
    let (lo, hi) = (a.max(c), b.min(d));
    if lo <= hi { Some((lo, hi)) } else { None }
}

/// Values for which the predicate is true, and for which it is false
fn predicate_domains(predicate: &Predicate) -> (Option<Range>, Option<Range>) {
    match *predicate {
        Predicate::Always => (Some((i64::MIN, i64::MAX)), None),
        Predicate::Lt(m) => (Some((i64::MIN, m - 1)), Some((m, i64::MAX))),
        Predicate::Gt(m) => (Some((m + 1, i64::MAX)), Some((i64::MIN, m))),
    }
}

/// Sort ranges and join any that overlap or touch
fn simplify_ranges(mut ranges: Vec<Range>) -> Vec<Range> {
    ranges.sort(); // sorts by first value
    let mut merged: Vec<Range> = Vec::new();
    for (lo, hi) in ranges {
        let n = merged.len();
        if n > 0 && lo <= merged[n - 1].1 + 1 {
            // Overlaps or touches the previous range, so extend it
            merged[n - 1].1 = merged[n - 1].1.max(hi);
        } else {
            merged.push((lo, hi));
        }
    }
    merged
}

/// Run the instructions backwards to find every range of inputs that end at target
fn find_possible_ranges(instructions: &[Instruction], target: i64) -> Vec<Range> {
    // A list of individual values gets too big to store the possible values, so we need to store ranges instead.
    let mut possibles: Vec<Range> = vec![(target, target)];
    for ins in instructions.iter().rev() {
        let (true_range, false_range) = predicate_domains(&ins.predicate);
        let mut new_possibles: Vec<Range> = Vec::new();
        for (lo, hi) in possibles {
            let cand_range = match ins.op {
                Op::Add(n) => (lo - n, hi - n),
                Op::Sub(n) => (n - hi, n - lo),
            };
            // Add any post-operation range for which the predicate matches
            if let Some(tr) = true_range {
                if let Some(r) = intersect(cand_range, tr) {
                    new_possibles.push(r);
                }
            }
            // Add any pre-operation range for which the predicate does not match
            if let Some(fr) = false_range {
                if let Some(r) = intersect((lo, hi), fr) {
                    // Predicate was false, so instruction was skipped.
                    new_possibles.push(r);
                }
            }
        }
        possibles = simplify_ranges(new_possibles);
    }
    possibles
}

fn main() {
    let contents = fs::read_to_string("input.txt").expect("Could not read file");
    let instructions: Vec<Instruction> = contents.lines().map(parse).collect();
    let part1_output = find_output(&instructions, 2026);
    let possible_ranges = find_possible_ranges(&instructions, 2026);
    let part2_num_inputs: i64 = possible_ranges.iter().map(|(lo, hi)| hi - lo + 1).sum();
    println!("Part 1: output location ID is {}", part1_output); //70726476
    println!(
        "Part 2: there are {} possible input location IDs",
        part2_num_inputs
    ); // 225739115348332
}
