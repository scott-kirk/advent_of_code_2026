use std::fs::File;
use std::io::{self, BufRead, BufReader};

fn main() -> io::Result<()> {
    let file: File = File::open("src/bin/day_3/input.txt")?;
    let reader: BufReader<File> = BufReader::new(file);
    let mut tree_farm: Vec<Vec<bool>> = Vec::new();
    for line in reader.lines() {
        let mut tree_farm_row: Vec<bool> = Vec::new();
        for tree in line.unwrap().chars() {
            tree_farm_row.push(match tree {
                '.' => false,
                '#' => true,
                other => panic!("unknown char: ${other}"),
            });
        }
        tree_farm.push(tree_farm_row);
    }

    let mut tree_square_count = 0;
    for start_tree_row_idx in 0..tree_farm.len() {
        let start_tree_row = tree_farm.get(start_tree_row_idx).unwrap();
        for start_tree_idx in 0..start_tree_row.len() {
            if !start_tree_row.get(start_tree_idx).unwrap() {
                continue;
            }

            for end_tree_idx in (start_tree_idx + 1)..start_tree_row.len() {
                if !start_tree_row.get(end_tree_idx).unwrap() {
                    continue;
                }

                let tree_square_size = end_tree_idx - start_tree_idx;

                let expected_end_tree_row_idx = start_tree_row_idx + tree_square_size;

                if expected_end_tree_row_idx >= tree_farm.len() {
                    continue;
                }

                let end_tree_row = tree_farm.get(expected_end_tree_row_idx).unwrap();
                if *end_tree_row.get(start_tree_idx).unwrap() == true
                    && *end_tree_row.get(end_tree_idx).unwrap() == true
                {
                    tree_square_count += 1;
                }
            }
        }
    }

    println!("Final answer: {tree_square_count}");
    Ok(())
}
