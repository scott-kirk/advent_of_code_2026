use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::collections::HashMap;

fn top_3_common_multiplier(counts: &HashMap<i32, i32>) -> i32 {
    let mut first_common: (i32, i32) = (0, i32::MIN);
    let mut second_common: (i32, i32) = (0, i32::MIN);
    let mut third_common: (i32, i32) = (0, i32::MIN);
    for (&number, &count) in counts {
        if count > first_common.1 {
            third_common = second_common;
            second_common = first_common;
            first_common.0 = number;
            first_common.1 = count;
            continue;
        }
        if count > second_common.1 {
            third_common = second_common;
            second_common.0 = number;
            second_common.1 = count;
            continue;
        }
        if count > third_common.1 {
            third_common.0 = number;
            third_common.1 = count;
            continue;
        }
    }
    let final_answer = first_common.0 * second_common.0 * third_common.0;
    return final_answer;
}

fn top_3_uncommon_multiplier(counts: &HashMap<i32, i32>) -> i32 {
    let mut first_uncommon: (i32, i32) = (0, i32::MAX);
    let mut second_uncommon: (i32, i32) = (0, i32::MAX);
    let mut third_uncommon: (i32, i32) = (0, i32::MAX);
    for (&number, &count) in counts {
        if count < first_uncommon.1 {
            third_uncommon = second_uncommon;
            second_uncommon = first_uncommon;
            first_uncommon.0 = number;
            first_uncommon.1 = count;
            continue;
        }
        if count < second_uncommon.1 {
            third_uncommon = second_uncommon;
            second_uncommon.0 = number;
            second_uncommon.1 = count;
            continue;
        }
        if count < third_uncommon.1 {
            third_uncommon.0 = number;
            third_uncommon.1 = count;
            continue;
        }
    }

    let final_answer = first_uncommon.0 * second_uncommon.0 * third_uncommon.0;
    return final_answer;
}

fn main() -> io::Result<()> {
    let file: File = File::open("src/bin/day_1/input.txt")?;
    let reader: BufReader<File> = BufReader::new(file);
    let mut counts: HashMap<i32, i32> = HashMap::new();
    for line in reader.lines() {
        let num: i32 = match line?.parse::<i32>() {
            Ok(number) => number,
            Err(error) => panic!("Not a number: {error}"),
        };
        counts.entry(num).and_modify(|num| *num += 1).or_insert(0);
    }
    let part_1_answer = top_3_common_multiplier(&counts);
    println!("Part 1 answer: {part_1_answer}");
    let part_2_answer = top_3_uncommon_multiplier(&counts);
    println!("Part 2 answer: {part_2_answer}");
    Ok(())
}
