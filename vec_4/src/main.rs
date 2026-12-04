use std::fs;

fn min_instructions(barcode: &[u8]) -> usize {
    let n = barcode.len();

    let known: Vec<(usize, u8)> = barcode
        .iter()
        .copied()
        .enumerate()
        .filter(|&(_, c)| c != b'?')
        .collect();

    let mut pattern = vec![(0, b'?'); n];

    for k in 1..=n {
        let mut valid = true;

        for &(i, color) in &known {
            let pos = i % k;

            if pattern[pos].0 != k {
                pattern[pos] = (k, color);
            } else if pattern[pos].1 != color {
                valid = false;
                break;
            }
        }

        if valid {
            return k;
        }
    }

    n
}

fn main() {
    let input = fs::read_to_string("input.txt").unwrap();

    let barcode: Vec<u8> = input
        .bytes()
        .filter(|c| !c.is_ascii_whitespace())
        .collect();

    println!("{}", min_instructions(&barcode));
}
