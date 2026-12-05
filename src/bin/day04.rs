use std::{fs, io};

fn main() -> io::Result<()> {
    part_one("inputs/day04.txt")?;

    Ok(())
}

fn part_one(filename: &str) -> io::Result<()> {
    let content = fs::read_to_string(filename)?;
    let mut instruction_count = 0;
    let barcodes: Vec<&str> = content.lines().collect();

    for barcode in barcodes {
        instruction_count += get_instruction_count(barcode, 1);
    }

    println!("Number of instructions: {}", instruction_count);

    Ok(())
}

fn get_instruction_count(barcode: &str, count: usize) -> i32 {
    let mut instruction_groups = vec![String::new(); count];

    // break barcode into n substrings, where each substring contains
    // every nth character
    for (i, c) in barcode.chars().enumerate() {
        instruction_groups[i % count].push(c);
    }

    // check if all characters in substring match
    for group in &instruction_groups {
        let instructions: String = group.chars().filter(|&x| x != '?').collect();
        if instructions.len() == 1 || instructions.len() == 0 {
            continue;
        }

        // if not all characters match, call recursively with higher
        // instruction group count
        if !instructions.as_bytes().windows(2).all(|x| x[0] == x[1]) {
            return get_instruction_count(barcode, count + 1);
        }
    }

    instruction_groups.len() as i32
}
