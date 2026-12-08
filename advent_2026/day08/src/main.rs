use std::{fs, println};

fn generate_password(seed: &str, password_start: usize, password_length: usize) -> String {
    let mut working = seed.to_string();
    let mut pointer = 0;
    while working.len() < password_start + password_length {
        let append: String = working[pointer..=(2 * pointer)].chars().rev().collect();
        working.push_str(&append);
        pointer += 1;
    }
    return working[password_start - 1..password_start - 1 + password_length].to_string();
}

/// Every char after seed is a copy from earlier, so keep jumping back until
/// we get to the seed.
///
/// Chunk k is a reversed copy of [k..=2k] with k+1 chars.
///
/// index:  0 1 2 3 4 | 5 | 6 7 | 8 9 10
///         a b c d e | a | c b | e d c
///         seed      |k=0| k=1 | k=2
///
fn find_char_at_index(seed: &str, mut index: usize) -> char {
    while index >= seed.len() {
        // Skip seed, then whole chunks one by one, until `adjusted` is inside chunk k.
        let mut adjusted = index - seed.len();
        let mut k = 0;
        while adjusted >= k + 1 {
            adjusted -= k + 1; // ignore one more chunk
            k += 1; // next chunk is bigger
        }
        // Now adjusted is position within chunk k.
        // Chunk k is a reversed copy of [k..=2k], so its `adjusted`-th char
        // comes from 2k - adjusted.
        index = 2 * k - adjusted;
    }
    return seed.as_bytes()[index] as char;
}

fn main() {
    let contents = fs::read_to_string("input.txt").expect("Could not read file");
    let mut values = contents.lines().map(|l| l.split_once(": ").unwrap().1);
    let seed = values.next().unwrap();
    let password_start: usize = values.next().unwrap().parse().unwrap();
    let password_length: usize = values.next().unwrap().parse().unwrap();

    let password_p1 = generate_password(seed, password_start, password_length);
    let password_p2: String = (0..password_length)
        .map(|i| find_char_at_index(seed, 100000000000000 + password_start - 1 + i))
        .collect();

    println!("Part 1: password is {password_p1}");
    println!("Part 2: password is {password_p2}");
}

#[cfg(test)]
mod tests {
    use std::assert_eq;

    use super::*;

    #[test]
    fn identical_chunks_are_compatible() {
        let seed = "abcde";
        assert_eq!(find_char_at_index(seed, 0), 'a');
        assert_eq!(find_char_at_index(seed, 1), 'b');
        assert_eq!(find_char_at_index(seed, 2), 'c');
        assert_eq!(find_char_at_index(seed, 3), 'd');
        assert_eq!(find_char_at_index(seed, 4), 'e');
        assert_eq!(find_char_at_index(seed, 5), 'a');
        assert_eq!(find_char_at_index(seed, 6), 'c');
        assert_eq!(find_char_at_index(seed, 7), 'b');
        assert_eq!(find_char_at_index(seed, 8), 'e');
        assert_eq!(find_char_at_index(seed, 9), 'd');
        assert_eq!(find_char_at_index(seed, 10), 'c');
        assert_eq!(find_char_at_index(seed, 11), 'c');
        assert_eq!(find_char_at_index(seed, 12), 'a');
        assert_eq!(find_char_at_index(seed, 13), 'e');
        assert_eq!(find_char_at_index(seed, 14), 'd');
        assert_eq!(find_char_at_index(seed, 15), 'e');
        assert_eq!(find_char_at_index(seed, 16), 'b');
        assert_eq!(find_char_at_index(seed, 17), 'c');
        assert_eq!(find_char_at_index(seed, 18), 'a');
        assert_eq!(find_char_at_index(seed, 19), 'e');
        assert_eq!(find_char_at_index(seed, 20), 'c');
        assert_eq!(find_char_at_index(seed, 21), 'd');
        assert_eq!(find_char_at_index(seed, 22), 'e');
        assert_eq!(find_char_at_index(seed, 23), 'b');
        assert_eq!(find_char_at_index(seed, 24), 'c');
    }
}
