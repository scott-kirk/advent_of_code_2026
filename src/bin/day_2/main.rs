use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead, BufReader};

fn part_1_answer() -> i32 {
    let file: File = File::open("src/bin/day_2/input.txt").unwrap();
    let reader: BufReader<File> = BufReader::new(file);
    let waypoint_sequence = "roygbv";
    let mut waypoint_idxs: HashMap<char, i32> = HashMap::new();
    for i in 0..waypoint_sequence.len() {
        waypoint_idxs.insert(
            waypoint_sequence.chars().nth(i).unwrap(),
            i32::try_from(i).unwrap(),
        );
    }
    let waypoint_sequence_length = i32::try_from(waypoint_sequence.len()).unwrap();
    let starting_waypoint_idx = 0;

    let mut current_waypoint_idx = starting_waypoint_idx;
    let mut total_distance = 0;
    for line in reader.lines() {
        match line.unwrap().parse::<String>() {
            Ok(waypoint_ids) => {
                for waypoint_id in waypoint_ids.chars() {
                    let new_waypoint_idx = waypoint_idxs.get(&waypoint_id).unwrap();
                    if current_waypoint_idx < *new_waypoint_idx {
                        total_distance += new_waypoint_idx - current_waypoint_idx;
                    } else if current_waypoint_idx == *new_waypoint_idx {
                        total_distance += waypoint_sequence_length;
                    } else {
                        total_distance +=
                            (waypoint_sequence_length - current_waypoint_idx) + new_waypoint_idx;
                    }
                    current_waypoint_idx = *new_waypoint_idx;
                }
            }
            Err(error) => panic!("Not a number: {error}"),
        };
    }
    return total_distance;
}

fn part_2_answer() -> i32 {
    let file: File = File::open("src/bin/day_2/input.txt").unwrap();
    let reader: BufReader<File> = BufReader::new(file);
    let mut waypoint_counts: HashMap<char, i32> = HashMap::new();
    for line in reader.lines() {
        match line.unwrap().parse::<String>() {
            Ok(waypoint_ids) => {
                for waypoint_id in waypoint_ids.chars() {
                    waypoint_counts
                        .entry(waypoint_id)
                        .and_modify(|num| *num += 1)
                        .or_insert(1);
                }
            }
            Err(error) => panic!("Not a number: {error}"),
        };
    }
    let waypoint_sequence = "roygbv";
    let optimal_waypoint_order = "rvbgyo";
    let mut waypoint_idxs: HashMap<char, i32> = HashMap::new();
    for i in 0..waypoint_sequence.len() {
        waypoint_idxs.insert(
            waypoint_sequence.chars().nth(i).unwrap(),
            i32::try_from(i).unwrap(),
        );
    }
    let waypoint_sequence_length = i32::try_from(waypoint_sequence.len()).unwrap();
    let starting_waypoint_idx = 0;

    let mut current_waypoint_idx = starting_waypoint_idx;
    let mut total_distance = 0;
    for optimal_waypoint in optimal_waypoint_order.chars() {
        if !waypoint_counts.contains_key(&optimal_waypoint) {
            continue;
        }
        let new_waypoint_idx = waypoint_idxs.get(&optimal_waypoint).unwrap();
        let new_distance: i32;
        if current_waypoint_idx < *new_waypoint_idx {
            new_distance = new_waypoint_idx - current_waypoint_idx;
        } else if current_waypoint_idx == *new_waypoint_idx {
            new_distance = waypoint_sequence_length;
        } else {
            new_distance = (waypoint_sequence_length - current_waypoint_idx) + new_waypoint_idx;
        }
        total_distance += new_distance;
        current_waypoint_idx = *new_waypoint_idx;
        let waypoint_count = waypoint_counts.get(&optimal_waypoint).unwrap();
        if *waypoint_count > 1 {
            total_distance += waypoint_sequence_length * (waypoint_count - 1);
        }

    }
    return total_distance;
}

fn main() -> io::Result<()> {
    let part_1_answer = part_1_answer();
    println!("Part 1 answer: {part_1_answer}");

    let part_2_answer = part_2_answer();
    println!("Part 2 answer: {part_2_answer}");
    Ok(())
}
