use crate::helpers;
use std::collections::HashMap;
use std::io;

const DAY_NUM: u8 = 1;

pub fn run(data_type: String) -> io::Result<()> {
    println!("This is Day {}", DAY_NUM);
    let in_lines = helpers::data_reader::read_data(&DAY_NUM, data_type)?;
    part_one(&in_lines);
    part_two(&in_lines);

    Ok(())
}

fn part_one(in_lines: &[String]) {
    let mut results: HashMap<String, i32> = HashMap::new();
    for value in in_lines {
        if let Some(tmp_num) = results.get(value) {
            results.insert(value.to_string(), tmp_num + 1);
        } else {
            results.insert(value.to_string(), 1);
        }
    }
    let mut ans: i32 = 1;
    let mut cnt: i32 = 3; // num of values we need
    while cnt > 0 {
        if let Some(key) = results
            .iter()
            .max_by_key(|(_, value)| *value)
            .map(|(key, _)| key.clone())
        {
            _ = results.remove(&key);
            ans *= key.parse::<i32>().unwrap();
        }
        cnt -= 1;
    }
    println!("Part 1 Answer: {ans}");
}

fn part_two(in_lines: &[String]) {
    let mut results: HashMap<String, i32> = HashMap::new();
    for value in in_lines {
        if let Some(tmp_num) = results.get(value) {
            results.insert(value.to_string(), tmp_num + 1);
        } else {
            results.insert(value.to_string(), 1);
        }
    }
    let mut ans: i32 = 1;
    let mut cnt: i32 = 3; // num of values we need
    while cnt > 0 {
        if let Some(key) = results
            .iter()
            .min_by_key(|(_, value)| *value)
            .map(|(key, _)| key.clone())
        {
            _ = results.remove(&key);
            ans *= key.parse::<i32>().unwrap();
        }
        cnt -= 1;
    }
    println!("Part 2 Answer: {ans}");
}
