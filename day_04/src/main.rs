use std::{fs, iter::zip};

const COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn working_instructions(barcode: &str, instructions: &str) -> bool {
    let extended: String =
        (instructions.repeat(barcode.len() / instructions.len() + 1))[0..barcode.len()].to_string();
    for (b, i) in zip(barcode.chars(), extended.chars()) {
        if b != i && b != '?' {
            return false;
        }
    }
    return true;
}

fn min_instructions(barcode: &str, prefix: &str) -> i32 {
    // println!("Checking prefix '{}' for '{}'", prefix, barcode);
    if prefix.len() > 0 && working_instructions(barcode, prefix) {
        // println!("{} works!", prefix);
        return prefix.len() as i32;
    }
    let next = barcode.as_bytes()[prefix.len()];
    if next != b'?' {
        let together = format!("{}{}", prefix, next as char);
        return min_instructions(barcode, together.as_str());
    } else {
        let mut min = -1;
        for c in COLORS {
            let together = format!("{}{}", prefix, c as char);
            let result = min_instructions(barcode, together.as_str());
            if result > -1 {
                if min == -1 || result < min {
                    min = result;
                }
            }
        }
        return min;
    }
}

fn main() {
    let contents = fs::read_to_string("input.txt").expect("Should have been able to read the file");
    let mut sum = 0;
    for line in contents.lines() {
        sum += min_instructions(line, "");
    }
    println!("Total: {}", sum);
}
