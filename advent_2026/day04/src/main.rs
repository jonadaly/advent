use std::fs;

fn compatible(chunks: &[&str]) -> bool {
    for idx in 0..chunks[0].len() {
        let mut letter = b'?';
        for chunk in chunks {
            let new_letter = chunk.as_bytes().get(idx).copied().unwrap_or(b'?');
            if new_letter == b'?' {
                continue;
            }
            if letter == b'?' {
                letter = new_letter;
                continue;
            }
            if new_letter != letter {
                return false;
            }
        }
    }
    return true;
}

fn fewest_instructions(barcode: &str) -> usize {
    for n in 1..=barcode.len() {
        let chunks = barcode
            .as_bytes()
            .chunks(n)
            .map(str::from_utf8)
            .collect::<Result<Vec<&str>, _>>()
            .unwrap();
        if compatible(&chunks) {
            return n;
        }
    }
    panic!("Couldn't solve {}", barcode);
}

fn main() {
    let contents = fs::read_to_string("input.txt").expect("Could not read file");
    let barcodes: Vec<&str> = contents.lines().collect();

    let total_part1: usize = barcodes.iter().map(|b| fewest_instructions(b)).sum();
    let total_part2 = fewest_instructions(&barcodes.join(""));

    println!("Part 1: total instructions is {total_part1}"); // 8142
    println!("Part 2: combined instructions is {total_part2}"); // 1799
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identical_chunks_are_compatible() {
        assert!(compatible(&["??", "rr", "r?"]));
        assert!(compatible(&["?", "r", "r"]));
        assert!(compatible(&["?", "?"]));
        assert!(compatible(&["rgb", "rgb", "rgb"]));
        assert!(compatible(&["rgbr", "rg??", "?gb?"]));
        assert!(compatible(&["?g"]));
        assert!(compatible(&["?"]));
        assert!(compatible(&["???", "???"]));
        assert!(compatible(&["?", "?", "r", "?", "?", "?", "?"]));
        assert!(!compatible(&["?g", "?r"]));
        assert!(!compatible(&["rbg", "rgb"]));
        assert!(!compatible(&["?", "r", "g"]));
        assert!(!compatible(&["r", "?", "g"]));
        assert!(!compatible(&["rgb", "rgr"]));
        assert!(!compatible(&["grr", "rrr"]));
        assert!(!compatible(&["r?b", "rgb", "r?g"]));
        assert!(!compatible(&["rg", "rg", "rg", "rb"]));
        assert!(!compatible(&["bg", "rg", "rg", "rg"]));
    }
}
