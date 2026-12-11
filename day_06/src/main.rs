use std::collections::{HashMap, HashSet};
use std::fs;

use itertools::Itertools;

fn draw_grid(inv_positions: &HashMap<(i32, i32), i32>) {
    let grid_size = inv_positions
        .keys()
        .map(|(x, y)| if x > y { *x } else { *y })
        .max()
        .unwrap();
    for y in 0..grid_size + 1 {
        for x in 0..grid_size + 1 {
            let node = inv_positions.get(&(x, y));
            if node.is_some() {
                print!("{:5}", node.unwrap());
            } else {
                print!("     ");
            }
        }
        println!();
    }
}

fn main() {
    let contents = fs::read_to_string("input.txt").expect("Should have been able to read the file");
    let mut nodes = HashMap::new();
    for line in contents.lines() {
        let parts = line.split("-").collect::<Vec<_>>();
        let lhs = parts[0].parse::<i32>().unwrap();
        for rhs in parts[1].split(",") {
            let rhs = rhs.parse::<i32>().unwrap();
            if !nodes.contains_key(&lhs) {
                nodes.insert(lhs, HashSet::<i32>::new());
            }
            if !nodes.contains_key(&rhs) {
                nodes.insert(rhs, HashSet::<i32>::new());
            }
            nodes.get_mut(&lhs).unwrap().insert(rhs);
            nodes.get_mut(&rhs).unwrap().insert(lhs);
        }
    }
    let all_connections = nodes.clone();
    // Iteratively remove the border nodes (those with < 4 connections) until only one
    // fully connected node is left
    // At the same time, fill out the positions of the nodes (orientation compatible with
    // the constraints will be figured out later)
    let center;
    let mut iteration = 0;
    let mut positions = HashMap::new();
    let mut inv_positions = HashMap::new();
    // inverted position -> id mapping
    // First, outer border with arbitrary corner
    // From then on, anchor them in the known positions in the previous corner
    let mut grid_size = 0;
    loop {
        let prev_nodes = nodes.clone();
        let counts: HashMap<&i32, usize> = HashMap::from_iter(
            prev_nodes
                .iter()
                .map(|(id, connections)| (id, connections.len())),
        );
        let border_nodes = counts
            .iter()
            .filter(|(_, c)| **c == 3)
            .map(|(v, _)| **v)
            .collect_vec();
        let corner_nodes = counts
            .iter()
            .filter(|(_, c)| **c == 2)
            .map(|(v, _)| **v)
            .collect_vec();
        let all_border: HashSet<i32> = HashSet::from_iter(itertools::chain![
            border_nodes.clone(),
            corner_nodes.clone()
        ]);
        println!(
            "Iteration {}, border length {}, /4 {}",
            iteration,
            all_border.len(),
            all_border.len() / 4
        );
        if iteration == 0 {
            grid_size = (all_border.len() / 4) as i32;
            // Anchor everything arbitrarily in one corner
            positions.insert(corner_nodes[0], (0, 0));
            inv_positions.insert((0_i32, 0_i32), corner_nodes[0]);

            // Set positions for everything in the border
            let mut current = corner_nodes[0];
            for idx in 0..all_border.len() - 1 {
                let current_pos = positions[&current];
                let next = all_connections[&current]
                    .intersection(&all_border)
                    .filter(|id| !positions.contains_key(id))
                    .collect_vec();
                let step_x;
                let step_y;
                if idx < all_border.len() / 4 {
                    (step_x, step_y) = (1, 0);
                } else if idx < 2 * all_border.len() / 4 {
                    (step_x, step_y) = (0, 1);
                } else if idx < 3 * all_border.len() / 4 {
                    (step_x, step_y) = (-1, 0);
                } else {
                    (step_x, step_y) = (0, -1);
                }
                let new_pos = (current_pos.0 + step_x, current_pos.1 + step_y);
                positions.insert(*next[0], new_pos);
                inv_positions.insert(new_pos, *next[0]);
                current = *next[0];
            }
        } else {
            // Set positions based on the previous border
            // Upper/lower border
            for x in iteration..grid_size - iteration + 1 {
                let known_pos = (x as i32, (iteration - 1) as i32);
                let known_node = inv_positions[&known_pos];
                let conns = all_connections[&known_node]
                    .intersection(&all_border)
                    .collect_vec();
                let new_node = *conns[0];
                let new_pos = (known_pos.0, known_pos.1 + 1);
                positions.insert(new_node, new_pos);
                inv_positions.insert(new_pos, new_node);

                let known_pos = (x as i32, (grid_size - iteration + 1) as i32);
                let known_node = inv_positions[&known_pos];
                let conns = all_connections[&known_node]
                    .intersection(&all_border)
                    .collect_vec();
                let new_node = *conns[0];
                let new_pos = (known_pos.0, known_pos.1 - 1);
                positions.insert(new_node, new_pos);
                inv_positions.insert(new_pos, new_node);
            }
            // left/right border
            for y in iteration..grid_size - iteration + 1 {
                let known_pos = ((iteration - 1) as i32, y as i32);
                let known_node = inv_positions[&known_pos];
                let conns = all_connections[&known_node]
                    .intersection(&all_border)
                    .collect_vec();
                let new_node = *conns[0];
                let new_pos = (known_pos.0 + 1, known_pos.1);
                positions.insert(new_node, new_pos);
                inv_positions.insert(new_pos, new_node);

                let known_pos = ((grid_size - iteration + 1) as i32, y as i32);
                let known_node = inv_positions[&known_pos];
                let conns = all_connections[&known_node]
                    .intersection(&all_border)
                    .collect_vec();
                let new_node = *conns[0];
                let new_pos = (known_pos.0 - 1, known_pos.1);
                positions.insert(new_node, new_pos);
                inv_positions.insert(new_pos, new_node);
            }
        }
        for border in itertools::chain![border_nodes, corner_nodes] {
            for connected in nodes.clone().get(&border).unwrap() {
                nodes.get_mut(&connected).unwrap().remove(&border);
            }
            nodes.remove(&border);
        }
        println!("Grid after iteration {}", iteration);
        draw_grid(&inv_positions);
        if nodes.len() == 1 {
            center = *nodes.iter().collect_vec()[0].0;
            println!("Final grid");
            draw_grid(&inv_positions);
            println!("\nCenter node: {}", center);
            break;
        }
        iteration += 1;
    }
    // Part 2
    // This is not a full solution, it is only doing shift and transpose, not orientation
    // But since the code above gives a different orientation each time, it is enough
    // to run it a few times to get a solution where the final positions match the
    // required ones
    println!("Position of given nodes");
    let mut pos1 = positions[&1];
    let mut pos2 = positions[&2];
    let mut pos3 = positions[&3];
    println!("Positions: {:?} {:?} {:?}", pos1, pos2, pos3);
    // Given: ID1: 47,30 ; ID2: 29,59
    let mut transpose = false;
    if pos2.1 - pos1.1 == 29 {
        println!("No transpose needed");
    } else if pos2.0 - pos1.0 == 29 {
        println!("Transpose needed");
        (pos1.0, pos1.1) = (pos1.1, pos1.0);
        (pos2.0, pos2.1) = (pos2.1, pos2.0);
        (pos3.0, pos3.1) = (pos3.1, pos3.0);
        transpose = true;
    } else {
        println!("Something else");
    }
    println!("Positions: {:?} {:?} {:?}", pos1, pos2, pos3);
    let (shift_x, shift_y) = (47 - pos1.0, 30 - pos1.1);
    (pos1.0, pos1.1) = (pos1.0 + shift_x, pos1.1 + shift_y);
    (pos2.0, pos2.1) = (pos2.0 + shift_x, pos2.1 + shift_y);
    (pos3.0, pos3.1) = (pos3.0 + shift_x, pos3.1 + shift_y);
    println!("Positions: {:?} {:?} {:?}", pos1, pos2, pos3);

    let mut pos_2026 = positions[&2026];
    if transpose {
        (pos_2026.0, pos_2026.1) = (pos_2026.1, pos_2026.0);
    }
    (pos_2026.0, pos_2026.1) = (pos_2026.0 + shift_x, pos_2026.1 + shift_y);
    println!("Position for ID 2026: {:?}", pos_2026);
}
