use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead, BufReader};

fn main() -> io::Result<()> {
    part_one("inputs/day01.txt")?;
    part_two("inputs/day01.txt")?;

    Ok(())
}

fn part_one(filename: &str) -> io::Result<()> {
    let mut ids: HashMap<String, i32> = HashMap::new();

    let file = File::open(filename)?;
    let buf = BufReader::new(file).lines();

    // Iterate over txt file and update hashmap
    for line in buf {
        let line = line?;

        if let Some(key) = ids.get_mut(&line) {
            *key += 1;
        } else {
            ids.insert(line, 1);
        }
    }

    let mut pairs: Vec<_> = ids.iter().collect();
    pairs.sort_by(|a, b| b.1.cmp(a.1));

    let answers: Vec<_> = pairs.into_iter().map(|(k, _)| k).take(3).collect();
    println!("{:?}", answers);

    Ok(())
}

fn part_two(filename: &str) -> io::Result<()> {
    let mut ids: HashMap<String, i32> = HashMap::new();

    let file = File::open(filename)?;
    let buf = BufReader::new(file).lines();

    // Iterate over txt file and update hashmap
    for line in buf {
        let line = line?;

        if let Some(key) = ids.get_mut(&line) {
            *key += 1;
        } else {
            ids.insert(line, 1);
        }
    }

    let mut pairs: Vec<_> = ids.iter().collect();
    pairs.sort_by(|a, b| b.1.cmp(a.1));

    let answers: Vec<_> = pairs.into_iter().map(|(k, _)| k).rev().take(3).collect();
    println!("{:?}", answers);

    Ok(())
}
