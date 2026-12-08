use std::collections::HashSet;

#[derive(Debug)]
enum Operation {
    Append(i64),
    Multiply(i64),
    Divide(i64),
    Replace(i64, i64),
    Oct,
    Bksp,
}

struct Node {
    value: i64,
    remaining: i8,
}
const MAX_VALUE: i64 = 9999;

fn apply_op(current: i64, op: &Operation) -> i64 {
    let mut result = current;
    match op {
        Operation::Append(new) => result = result * 10 + new,
        Operation::Multiply(factor) => result *= factor,
        Operation::Divide(dividend) => result /= dividend,
        Operation::Replace(old, new) => {
            let replaced = format!("{}", current)
                .replace(format!("{}", old).as_str(), format!("{}", new).as_str());
            result = replaced.parse().unwrap();
        }
        Operation::Oct => result = format!("{:o}", current).parse().unwrap(),
        Operation::Bksp => result /= 10,
    }
    if result > MAX_VALUE { current } else { result }
}

fn parse_instructions(text: &str) -> Vec<Operation> {
    let mut result = Vec::new();
    for instruction in text.split_ascii_whitespace() {
        match &instruction[1..2] {
            "*" => result.push(Operation::Multiply(
                instruction[2..instruction.len() - 1].parse().unwrap(),
            )),
            "/" => result.push(Operation::Divide(
                instruction[2..instruction.len() - 1].parse().unwrap(),
            )),
            "o" => result.push(Operation::Oct),
            "b" => result.push(Operation::Bksp),
            _ => {
                let split = instruction[1..instruction.len() - 1]
                    .split("->")
                    .collect::<Vec<_>>();
                if split.len() == 2 {
                    result.push(Operation::Replace(
                        split[0].parse().unwrap(),
                        split[1].parse().unwrap(),
                    ));
                } else {
                    result.push(Operation::Append(split[0].parse().unwrap()));
                }
            }
        }
    }
    result
}

fn main() {
    let text = "[4] [*9] [6] [/2] [1->9] [*7] [0->9] [oct] [bksp]";
    let instructions = parse_instructions(text);
    let mut reachable = HashSet::new();
    // Part 1
    reachable.insert(0_i64);
    for _ in 0..3 {
        // Apply all operations to the currently reachable states
        for value in reachable.clone() {
            for op in instructions.iter() {
                reachable.insert(apply_op(value, op));
            }
        }
    }
    println!("Values: {:?}", reachable);
    println!("Summed values: {:?}", reachable.iter().sum::<i64>());

    // Part 2
    reachable.clear();
    reachable.insert(0_i64);
    let mut n_reachable = 1;
    loop {
        // Apply all operations to the currently reachable states
        for value in reachable.clone() {
            for op in instructions.iter() {
                reachable.insert(apply_op(value, op));
            }
        }
        println!("{} -> {}", n_reachable, reachable.len());
        if n_reachable == reachable.len() {
            break;
        }
        n_reachable = reachable.len();
    }
    println!("Summed values: {:?}", reachable.iter().sum::<i64>());
}
