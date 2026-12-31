use std::fs::File;
use std::io::{self, BufRead, BufReader};

fn part_1_answer(tree_farm: &Vec<Vec<bool>>) -> i32 {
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
    return tree_square_count;
}

fn part_2_answer(tree_farm: &Vec<Vec<bool>>) -> i32 {
    let mut rotated_tree_square_count = 0;
    for start_tree_row_idx in 0..tree_farm.len() {
        let start_tree_row = tree_farm.get(start_tree_row_idx).unwrap();
        for start_tree_idx in 0..start_tree_row.len() {
            if !start_tree_row.get(start_tree_idx).unwrap() {
                continue;
            }

            for end_tree_idx in (start_tree_idx + 1)..start_tree_row.len() {
                let tree_square_x_size = end_tree_idx - start_tree_idx;
                for vertical_tree_hunter_idx in (start_tree_row_idx + 1)..tree_farm.len() {
                    let tree_hunter_row = tree_farm.get(vertical_tree_hunter_idx).unwrap();
                    if *tree_hunter_row.get(end_tree_idx).unwrap() {
                        let tree_square_y_size = vertical_tree_hunter_idx - start_tree_row_idx;

                        let expected_bottom_left_x_idx_result = start_tree_idx.checked_sub(tree_square_y_size);
                        if expected_bottom_left_x_idx_result.is_none() {
                            continue;
                        }
                        let expected_bottom_left_x_idx = expected_bottom_left_x_idx_result.unwrap();
                        let expected_bottom_left_y_idx = start_tree_row_idx + tree_square_x_size;
                        if (expected_bottom_left_y_idx >= tree_farm.len())
                            || !*tree_farm
                                .get(expected_bottom_left_y_idx)
                                .unwrap()
                                .get(expected_bottom_left_x_idx)
                                .unwrap()
                        {
                            continue;
                        }

                        let expected_bottom_right_x_idx_result = end_tree_idx.checked_sub(tree_square_y_size);
                        if expected_bottom_right_x_idx_result.is_none() {
                            continue;
                        }
                        let expected_bottom_right_x_idx = expected_bottom_right_x_idx_result.unwrap();
                        let expected_bottom_right_y_idx =
                            vertical_tree_hunter_idx + tree_square_x_size;
                        if (expected_bottom_right_y_idx >= tree_farm.len())
                            || !*tree_farm
                                .get(expected_bottom_right_y_idx)
                                .unwrap()
                                .get(expected_bottom_right_x_idx)
                                .unwrap()
                        {
                            continue;
                        }
                        rotated_tree_square_count += 1;
                    }
                }
            }
        }
    }
    return rotated_tree_square_count + part_1_answer(tree_farm);
}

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

    let part_1_answer = part_1_answer(&tree_farm);
    println!("Part 1 answer: {part_1_answer}");

    let part_2_answer = part_2_answer(&tree_farm);
    println!("Part 2 answer: {part_2_answer}");
    Ok(())
}
