use std::fs;

const COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn find_instruction(barcode: &str, length: usize) -> Option<String> {
    assert!(length <= barcode.len());
    let mut instruction: String = barcode[0..length].to_string();
    // println!("Verifying {}", instruction);
    for (chunk_index, chunk) in barcode.as_bytes().chunks(length).enumerate() {
        // println!("\tVerifying chunk {}", chunk_index);
        for index in 0..length {
            if index >= chunk.len() {
                // we arrived at the end
                // println!("At end, all good.");
                return Some(instruction);
            }
            if chunk[index] != b'?' {
                if instruction.as_bytes()[index] == b'?' {
                    instruction.replace_range(
                        index..index + 1,
                        format!("{}", chunk[index] as char).as_str(),
                    );
                    // println!("Updating instruction to '{}'", instruction);
                }
                if instruction.as_bytes()[index] != chunk[index] {
                    // println!("Mismatch at index {}", index);
                    return None; // Mismatch
                }
            } else {
                // println!("Barcode is '?' at this position, cannot say anything");
            }
        }
    }
    Some(instruction)
}

fn find_minimum(barcode: &str) -> usize {
    for length in 1..barcode.len() {
        // println!("Checking instructions of length {}", length);
        let result = find_instruction(&barcode, length);
        if result.is_some() {
            // println!("Found a working instruction: {}", result.unwrap());
            return length;
        }
    }
    return barcode.len();
}
fn main() {
    let contents = fs::read_to_string("input.txt").expect("Should have been able to read the file");

    // Part 1:
    let mut sum = 0;
    for line in contents.lines() {
        sum += find_minimum(line);
    }
    println!("Part 1, sum: {}", sum);

    // Part 2:
    let no_newlines = contents.replace("\n", "");
    println!("Part 2, solution: {}", find_minimum(&no_newlines));
}
