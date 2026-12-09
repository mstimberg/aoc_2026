use std::collections::{HashMap, HashSet};
use std::fs;

fn main() {
    let contents = fs::read_to_string("input.txt").expect("Should have been able to read the file");
    let mut connections = HashSet::new();
    let mut nodes = HashSet::new();
    for line in contents.lines() {
        let parts = line.split("-").collect::<Vec<_>>();
        let lhs = parts[0].parse::<i32>().unwrap();
        for rhs in parts[1].split(",") {
            let rhs = rhs.parse::<i32>().unwrap();
            connections.insert((lhs, rhs));
            connections.insert((rhs, lhs));
            // A bit redundant, but simpler
            nodes.insert(rhs);
            nodes.insert(lhs);
        }
    }

    // Iteratively remove the border nodes (those with < 4 connections) until only one
    // fully connected node is left
    loop {
        println!("Total connections: {}", connections.len());
        let prev_nodes = nodes.clone();
        let counts: HashMap<&i32, usize> = HashMap::from_iter(prev_nodes.iter().map(|n| {
            (
                n,
                connections
                    .iter()
                    .filter(|(a, _)| *a == *n)
                    .collect::<Vec<_>>()
                    .len(),
            )
        }));
        let fully_connected = counts.iter().filter(|(_, c)| **c == 4).collect::<Vec<_>>();
        if fully_connected.len() == 1 {
            println!("Only one full connected left: {}", fully_connected[0].0);
            break;
        }
        for border in counts.iter().filter(|(_, c)| **c < 4).map(|(v, _)| **v) {
            for (a, b) in connections.clone() {
                if a == border || b == border {
                    connections.remove(&(a, b));
                }
                nodes.remove(&border);
            }
        }
    }
}
