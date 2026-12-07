use std::{collections::HashSet, fs};
fn main() {
    // Read in map as set of (row, col) coordinates
    let contents = fs::read_to_string("input.txt").expect("Should have been able to read the file");
    let mut trees = HashSet::new();
    for (row, line) in contents.lines().enumerate() {
        for (col, c) in line.chars().enumerate() {
            if c == '#' {
                trees.insert((row as i32, col as i32)); // avoid wrapping uints later
            }
        }
    }
    let trees = trees; // not mutating anymore
    let mut squares = 0;
    // Treat all trees as the potential upper left corner of a square and verify
    for ul in trees.iter() {
        // Find all potential upper right corners (same row and to the right)
        for ur in trees.iter().filter(|(r, c)| *r == ul.0 && *c > ul.1) {
            // Verify that the other corners are present
            let ll = (ul.0 + (ur.1 - ul.1), ul.1);
            let lr = (ll.0, ur.1);
            if trees.contains(&ll) && trees.contains(&lr) {
                // println!("Found square: {:?} - {:?} - {:?} - {:?}", ul, ur, ll, lr);
                squares += 1;
            }
        }
    }
    println!("Squares: {}", squares);

    // Part 2
    let mut squares = 0;
    // Treat all trees as the potential upper left corner of a square and verify
    for ul in trees.iter() {
        // Find all potential upper right corners (lower and to the right)
        for ur in trees
            .iter()
            .filter(|(r, c)| *r >= ul.0 && *c >= ul.1 && (*r, *c) != *ul)
        {
            // Verify that the other corners are present
            let ll = (ul.0 + (ur.1 - ul.1), ul.1 - (ur.0 - ul.0));
            let lr = (ll.0 + (ur.0 - ul.0), ll.1 + (ur.1 - ul.1));
            // Make sure that the "lower left" corner is not in the same row as the "upper left"
            // This avoids to count unrotated squares twice
            if ll.0 > ul.0 && trees.contains(&ll) && trees.contains(&lr) {
                //println!("Found square: {:?} - {:?} - {:?} - {:?}", ul, ur, ll, lr);
                squares += 1;
            }
        }
    }
    println!("Squares: {}", squares);
}
