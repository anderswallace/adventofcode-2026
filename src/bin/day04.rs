use std::{fs, io};

fn main() -> io::Result<()> {
    part_one("inputs/day04.txt")?;
    part_two("inputs/day04.txt")?;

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

fn part_two(filename: &str) -> io::Result<()> {
    let file_content = fs::read_to_string(filename)?;
    let content: String = file_content.lines().collect();

    let instruction_count = get_instruction_length(&content);
    println!("Single barcode instruction length: {}", instruction_count);

    Ok(())
}

fn get_instruction_length(barcode: &str) -> i32 {
    let mut substring = String::new();

    for (n, c) in barcode.chars().enumerate() {
        let n = n + 1;

        // add next character to candidate substring
        substring.push(c);
        let mut instructions: Vec<_> = substring.chars().collect();
        let mut is_equal = true;

        // check that repeating substring matches all positions in barcode
        for (i, ch) in ((0..n).cycle()).zip(barcode.chars()) {
            if ch == '?' || ch == instructions[i] {
                continue;
            }

            if instructions[i] == '?' {
                instructions[i] = ch;
                continue;
            }

            // break out to add another character if there is a mismatch
            is_equal = false;
            break;
        }

        if is_equal {
            return n as i32;
        }
    }

    unreachable!()
}
