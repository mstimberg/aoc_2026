use std::iter::IntoIterator;
use std::{collections::HashMap, fs};
 


fn main() {
    let rainbow: HashMap<_, _> = HashMap::<_, _>::from_iter(IntoIterator::into_iter([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]));
    let contents = fs::read_to_string("input.txt").expect("Should have been able to read the file");
    let program: Vec<_> = contents.chars().map(|c| rainbow.get(&c).unwrap()).collect();
    let mut current = &0;
    let mut distance = 0;
    for p in program.iter() {
        if *p > current {
            distance += *p - *current;
        } else {
            distance += (*p - *current) + 6;
        }
        current = p;
    }
    println!("Part 1: Distance: {}", distance);
    let mut counter = HashMap::<i32, i32>::new();
    for p in program {
        *counter.entry(*p).or_insert(0) += 1;
    }
    let mut current = 0;
    distance = 0;
    while counter.keys().len() > 0 {
        //println!("targets left: {:?}, current: {}", counter.keys(), current);
        // If the same as our current position is available, apply it as often as possible
        if counter.get(&current).is_some() {
            //println!("Found current, applying it as often as possible");
            distance += counter.remove(&current).unwrap() * 6;
            //println!("Distance is now: {}", distance);
        }
        // Find best solution and move to it
        for local_distance in (1..6).rev() {
            let target = (current + local_distance) % 6;
            //println!("Looking for target {}", target);
            if counter.get(&target).is_some() {
                distance += local_distance;
                current = target;
                //println!("Found.");
                *counter.entry(target).or_default() -= 1;
                if *counter.get(&target).unwrap() == 0 {
                    counter.remove(&target);
                }
                break;
            }            
        }
    //println!("Distance is now: {}", distance);
    }
    println!("Part 2: Max pos distance: {}", distance);
}
