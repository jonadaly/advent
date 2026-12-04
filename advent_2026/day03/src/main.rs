use std::{fs, println};

fn main() {
    let contents = fs::read_to_string("input.txt").expect("Could not read file");
    let layout: Vec<Vec<char>> = contents.lines().map(|x| x.chars().collect()).collect();

    let n_rows = layout.len() as isize;
    let n_cols = layout[0].len() as isize;

    let mut squares_p1 = 0;
    let mut squares_p2 = 0;

    for (r1, row1) in layout.iter().enumerate() {
        for (c1, cand1) in row1.iter().enumerate() {
            if *cand1 != '#' {
                continue;
            }
            for (r2, row2) in layout.iter().enumerate() {
                for (c2, cand2) in row2.iter().enumerate() {
                    if r2 < r1 || c2 <= c1 || *cand2 != '#' {
                        continue;
                    }
                    let diff_row = (r2 as isize) - (r1 as isize);
                    let diff_col = (c2 as isize) - (c1 as isize);

                    let r3 = (r1 as isize) + diff_col;
                    let c3 = (c1 as isize) - diff_row;
                    let r4 = (r2 as isize) + diff_col;
                    let c4 = (c2 as isize) - diff_row;

                    if !in_grid(r3, c3, n_rows, n_cols) || !in_grid(r4, c4, n_rows, n_cols) {
                        continue;
                    }

                    if layout[r3 as usize][c3 as usize] == '#'
                        && layout[r4 as usize][c4 as usize] == '#'
                    {
                        squares_p2 += 1;
                        if r1 == r2 {
                            squares_p1 += 1;
                        }
                    }
                }
            }
        }
    }

    println!("Part 1: {squares_p1} squares"); // 331
    println!("Part 2: {squares_p2} squares"); // 1369
}

fn in_grid(r: isize, c: isize, n_rows: isize, n_cols: isize) -> bool {
    r >= 0 && r < n_rows && c >= 0 && c < n_cols
}
