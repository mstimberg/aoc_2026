use std::{collections::HashMap, fs};

#[derive(Debug)]
enum Instruction {
    At(i32, i32),
    Between(String, String),
    Relative(i32, i32, String),
}

fn find_position(name: &str, instructions: &HashMap<&str, Instruction>) -> (i32, i32) {
    assert!(instructions.contains_key(name), "Name not found: {}", name);
    let ins = &instructions[name];
    match ins {
        Instruction::At(x, y) => (*x, *y),
        Instruction::Between(A, B) => {
            let pos_A = find_position(A.as_str(), &instructions);
            let pos_B = find_position(B.as_str(), &instructions);
            ((pos_A.0 + pos_B.0) / 2, (pos_A.1 + pos_B.1) / 2)
        }
        Instruction::Relative(dx, dy, target) => {
            let target_pos = find_position(target.as_str(), &instructions);
            (target_pos.0 + dx, target_pos.1 + dy)
        }
    }
}
fn main() {
    let contents = fs::read_to_string("input.txt").expect("Should have been able to read the file");
    let mut instructions = HashMap::new();
    for line in contents.lines() {
        let tokens = line.split(" ").collect::<Vec<_>>();
        if tokens.is_empty() {
            continue;
        }
        let name = tokens[0];
        // Skip tokens[1] == "is"
        if tokens[2] == "at" {
            let position = tokens[3]
                .split(",")
                .map(|s| s.parse::<i32>().unwrap())
                .collect::<Vec<_>>();
            instructions.insert(name, Instruction::At(position[0], position[1]));
        } else if tokens[2] == "between" {
            instructions.insert(
                name,
                Instruction::Between(tokens[3].to_string(), tokens[5].to_string()),
            );
        } else {
            let position = tokens[2]
                .split(",")
                .map(|s| s.parse::<i32>().unwrap())
                .collect::<Vec<_>>();
            // Skip tokens[3] == "from"
            instructions.insert(
                name,
                Instruction::Relative(position[0], position[1], tokens[4].to_string()),
            );
        }
    }
    // for (name, ins) in instructions {
    //     println!("{}: {:?}", name, ins);
    // }
    let shovel = find_position("SHOVEL", &instructions);
    println!("Shovel is at {:?}", shovel);
}
