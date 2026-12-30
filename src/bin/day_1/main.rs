use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::collections::HashMap;

fn top_3_common_multiplier(counts: &HashMap<i32, i32>) -> i32 {
    let mut first_common: (i32, i32) = (0, 0);
    let mut second_common: (i32, i32) = (0, 0);
    let mut third_common: (i32, i32) = (0, 0);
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
    println!("Most common: {first_common:?}, second common: {second_common:?}, third common: {third_common:?}");

    let final_answer = first_common.0 * second_common.0 * third_common.0;
    println!("Final answer: {final_answer}");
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
    println!("Number map: {counts:?}");
    let final_answer = top_3_common_multiplier(&counts);
    println!("Final answer: {final_answer}");
    Ok(())
}
