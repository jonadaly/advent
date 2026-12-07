use itertools::iproduct;
use std::{collections::HashSet, fs, println};

#[derive(Debug)]
enum Button {
    Append(i64),
    Multiply(i64),
    Divide(i64),
    Replace(String, String),
    Octal,
    Backspace,
}

fn parse_button(raw: &str) -> Button {
    let label = raw.trim_start_matches('[').trim_end_matches(']');
    if let Some(n) = label.strip_prefix('*') {
        Button::Multiply(n.parse().unwrap())
    } else if let Some(n) = label.strip_prefix('/') {
        Button::Divide(n.parse().unwrap())
    } else if let Some((from, to)) = label.split_once("->") {
        Button::Replace(from.to_string(), to.to_string())
    } else if label == "oct" {
        Button::Octal
    } else if label == "bksp" {
        Button::Backspace
    } else {
        Button::Append(
            label
                .parse()
                .unwrap_or_else(|_| panic!("Couldn't parse: {raw}")),
        )
    }
}

fn press_button(button: &Button, val: i64) -> i64 {
    return match button {
        Button::Append(digit) => (val * 10) + digit,
        Button::Multiply(n) => val * n,
        Button::Divide(n) => val / n,
        Button::Replace(from, to) => val.to_string().replace(from, to).parse().unwrap(),
        Button::Octal => format!("{val:o}").parse().unwrap(),
        Button::Backspace => val / 10, // rounding down
    };
}

fn dfs(buttons: &[Button], val: i64, seen: &mut HashSet<i64>) {
    if seen.contains(&val) || val > 9999 {
        // dead end
        return;
    }
    seen.insert(val);
    for button in buttons {
        dfs(buttons, press_button(button, val), seen);
    }
}

fn main() {
    let contents = fs::read_to_string("input.txt").expect("Could not read file");
    let buttons: Vec<Button> = contents.split_whitespace().map(parse_button).collect();

    let mut possible_p1: HashSet<i64> = HashSet::new();
    for (a, b, c) in iproduct!(&buttons, &buttons, &buttons) {
        let mut val = 0;
        val = press_button(a, val);
        val = press_button(b, val);
        val = press_button(c, val);
        possible_p1.insert(val);
    }

    let mut possible_p2: HashSet<i64> = HashSet::new();
    dfs(&buttons, 0, &mut possible_p2);

    println!(
        "Part 1: sum of possibilities is {}",
        possible_p1.iter().sum::<i64>()
    ); // 15355
    println!(
        "Part 2: sum of possibilities is {}",
        possible_p2.iter().sum::<i64>()
    ); // 43548514
}
