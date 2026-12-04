use std::iter::IntoIterator;
use std::{collections::HashMap, fs};
 


fn main() {
    let rainbow: HashMap<_, _> = HashMap::<_, _>::from_iter(IntoIterator::into_iter([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]));
    let contents = fs::read_to_string("input.txt").expect("Should have been able to read the file");
    let program: Vec<_> = contents.chars().map(|c| rainbow.get(&c).unwrap()).collect();
    let mut current = &0;
    let mut distance = 0;
    for p in program {
        if p > current {
            distance += *p - *current;
        } else {
            distance += (*p - *current) + 6;
        }
        current = p;
    }
    println!("Distance: {}", distance);
}
