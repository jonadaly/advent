use nalgebra::DMatrix;
use num_complex::Complex;
use regex::Regex;
use std::collections::HashMap;
use std::fs;

// Make rules into linear algebra, and solve using least squares.
fn solve(input: &str) -> HashMap<&str, Complex<i64>> {
    // Each rule as an equation, e.g.
    // A is at 10,20 -> A = (10,20)
    // B is +17,-161 from A -> B − A = (17,−161)
    // D is between E and B -> 2D − E − B = (0,0)
    struct Equation<'a> {
        terms: Vec<(&'a str, f64)>,
        rhs: Complex<i64>,
    }

    let absolute = Regex::new(r"^(\w+) is at (\d+),(\d+)$").unwrap();
    let relative = Regex::new(r"^(\w+) is ([+-]\d+),([+-]\d+) from (\w+)$").unwrap();
    let between = Regex::new(r"^(\w+) is between (\w+) and (\w+)$").unwrap();

    // Turn rules into equations.
    let equations: Vec<Equation> = input
        .lines()
        .map(|line| {
            if let Some(c) = absolute.captures(line) {
                let (_, [name, x, y]) = c.extract();
                Equation {
                    terms: vec![(name, 1.0)],
                    rhs: Complex::new(x.parse().unwrap(), y.parse().unwrap()),
                }
            } else if let Some(c) = relative.captures(line) {
                let (_, [name, x, y, from]) = c.extract();
                Equation {
                    terms: vec![(name, 1.0), (from, -1.0)],
                    rhs: Complex::new(x.parse().unwrap(), y.parse().unwrap()),
                }
            } else if let Some(c) = between.captures(line) {
                let (_, [name, a, b]) = c.extract();
                Equation {
                    terms: vec![(name, 2.0), (a, -1.0), (b, -1.0)],
                    rhs: Complex::new(0, 0),
                }
            } else {
                panic!("Couldn't parse: {line}");
            }
        })
        .collect();

    // Assign names (A, B, etc) to a unique column number
    let mut column: HashMap<&str, usize> = HashMap::new();
    for (name, _) in equations.iter().flat_map(|eq| &eq.terms) {
        let next = column.len();
        column.entry(name).or_insert(next);
    }

    // So we're setting up to solve Ax = b, where:
    // A (rules × names) is each rule's coefficient for each name
    // x (names × 2) is the unknown x,y coordinates of every name
    // b (rules × 2) is each rule's right-hand side: absolute coordinates, offset, or 0
    let mut mat_a = DMatrix::<f64>::zeros(equations.len(), column.len());
    let mut mat_b = DMatrix::<f64>::zeros(equations.len(), 2);
    for (row, eq) in equations.iter().enumerate() {
        for (name, coeff) in &eq.terms {
            mat_a[(row, column[name])] += coeff;
        }
        mat_b[(row, 0)] = eq.rhs.re as f64;
        mat_b[(row, 1)] = eq.rhs.im as f64;
    }

    // More names than rules, so Ax = b has infinitely many solutions. Use SVD to
    // return the one with the smallest values (minimum norm).
    let mat_x = mat_a.svd(true, true).solve(&mat_b, 1e-9).unwrap();
    column
        .iter()
        .map(|(&name, &col)| {
            (
                name,
                Complex::new(
                    mat_x[(col, 0)].round() as i64,
                    mat_x[(col, 1)].round() as i64,
                ),
            )
        })
        .collect()
}

fn main() {
    let contents = fs::read_to_string("input.txt").expect("Could not read file");
    let positions = solve(&contents);
    let shovel = positions["SHOVEL"];
    let giant_x = positions["X"];
    println!("Part 1: SHOVEL is at {},{}", shovel.re, shovel.im); // 18890,14567
    println!("Part 2: X is at {},{}", giant_x.re, giant_x.im); // 10034,12343
}
