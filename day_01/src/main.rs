use std::{collections::HashMap, fs};

fn main() {
    let contents = fs::read_to_string("input.txt").expect("Should have been able to read the file");
    let ids: Vec<_> = contents
        .lines()
        .map(|line| line.parse::<i32>().unwrap())
        .collect();
    // Simple counter via HashMap
    let mut counter: HashMap<_, _> = HashMap::new();
    for id in ids {
        *counter.entry(id).or_insert(0) += 1;
    }
    let mut sorted: Vec<_> = counter.iter().collect();
    sorted.sort_by(|(_, v1), (_, v2)| v2.cmp(v1));
    println!(
        "Multiplied most common 3: {}",
        sorted[0].0 * sorted[1].0 * sorted[2].0
    );
    let len = sorted.len();
    println!(
        "Multiplied least common 3: {}",
        sorted[len - 1].0 * sorted[len - 2].0 * sorted[len - 3].0
    );
}
