use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::collections::HashMap;

fn main() -> io::Result<()> {
    let file: File = File::open("src/bin/day_2/input.txt")?;
    let reader: BufReader<File> = BufReader::new(file);
    let waypoint_sequence = "roygbv";
    let mut waypoint_idxs: HashMap<char, i32> = HashMap::new();
    for i in 0..waypoint_sequence.len() {
        waypoint_idxs.insert(waypoint_sequence.chars().nth(i).unwrap(), i32::try_from(i).unwrap());
    }
    let waypoint_sequence_length = i32::try_from(waypoint_sequence.len()).unwrap();
    let starting_waypoint_idx = 0;

    let mut current_waypoint_idx = starting_waypoint_idx;
    let mut total_distance = 0;
    for line in reader.lines() {
        match line?.parse::<String>() {
            Ok(waypoint_ids) => {
                for waypoint_id in waypoint_ids.chars() {
                    let new_waypoint_idx = waypoint_idxs.get(&waypoint_id).unwrap();
                    if current_waypoint_idx < *new_waypoint_idx {
                        total_distance += new_waypoint_idx - current_waypoint_idx;
                    } else if current_waypoint_idx == *new_waypoint_idx {
                        total_distance += waypoint_sequence_length;
                    } else {
                        total_distance += (waypoint_sequence_length - current_waypoint_idx) + new_waypoint_idx;
                    }
                    current_waypoint_idx = *new_waypoint_idx;
                }
            },
            Err(error) => panic!("Not a number: {error}"),
        };
    }
    println!("Final answer: {total_distance}");
    Ok(())
}
