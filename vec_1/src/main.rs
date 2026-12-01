use std::collections::HashMap;
use std::fs;

fn main() {
    let input = fs::read_to_string("input.txt")
        .expect("Failed to read input.txt");

    let mut counts: HashMap<i64, usize> = HashMap::new();


    for line in input.lines() {
        let line = line.trim();

        if line.is_empty() {
            continue;
        }

        let id = line.parse::<i64>()
            .expect("Invalid ID");

        *counts.entry(id).or_insert(0) += 1;
    }


    let mut entries: Vec<_> = counts.into_iter().collect();


    entries.sort_unstable_by(|a, b| a.1.cmp(&b.1));


    let result: i64 = entries.iter()
        .take(3)
        .map(|(id, _)| *id)
        .product();

    println!("Result: {result}");
}
