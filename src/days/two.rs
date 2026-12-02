use crate::helpers;
use std::collections::HashMap;
use std::io;

const DAY_NUM: u8 = 2;

pub fn run(data_type: String) -> io::Result<()> {
    println!("This is Day {}", DAY_NUM);
    let in_lines = helpers::data_reader::read_data(&DAY_NUM, data_type)?;
    part_one(&in_lines);
    part_two(&in_lines);

    Ok(())
}

struct Journey {
    map: HashMap<String, i32>,
    pos: String,
    dist: i32,
    length: i32,
}

impl Journey {
    // constructor
    fn new() -> Journey {
        let map = HashMap::from([
            ("r".to_string(), 0),
            ("o".to_string(), 1),
            ("y".to_string(), 2),
            ("g".to_string(), 3),
            ("b".to_string(), 4),
            ("v".to_string(), 5),
        ]);
        let pos = "r".to_string();
        let dist = 0;
        let length = 6;
        Journey {
            map,
            pos,
            dist,
            length,
        }
    }

    fn travel(&mut self, next_stop: &str) {
        let next: i32 = *self.map.get(next_stop).unwrap();
        let cur: i32 = *self.map.get(&self.pos).unwrap();
        if next - cur > 0 {
            self.dist += next - cur;
        } else if next == cur {
            self.dist += self.length;
        } else {
            self.dist += self.length - cur + next;
        }
        self.pos = next_stop.to_string(); // don't forget to set where you are
    }
}

fn part_one(in_lines: &[String]) {
    for dirs in in_lines {
        let mut journey = Journey::new();
        for dir in dirs.chars() {
            journey.travel(&dir.to_string());
        }
        println!("Part 1 Answer: {0}", journey.dist);
    }
}

fn part_two(in_lines: &[String]) {
    let order = "rvbgyo";
    for dirs in in_lines {
        let mut sorted: Vec<char> = dirs.chars().collect();
        sorted.sort_by_key(|c| order.chars().position(|x| x == *c).unwrap_or(usize::MAX));
        let sorted_string: String = sorted.into_iter().collect();
        let mut journey = Journey::new();
        for dir in sorted_string.chars() {
            journey.travel(&dir.to_string());
        }
        println!("Part 2 Answer: {0}", journey.dist);
    }
}
