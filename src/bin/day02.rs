use std::collections::{HashMap, VecDeque};
use std::{
    fs,
    io::{self},
};

fn main() -> io::Result<()> {
    part_one("inputs/day02.txt")?;
    part_two("inputs/day02.txt")?;
    Ok(())
}

fn part_one(filename: &str) -> io::Result<()> {
    let sequence = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut text: VecDeque<_> = fs::read_to_string(filename)?
        .chars()
        .filter(|x| sequence.contains(x))
        .collect();
    let mut steps = 0;

    let mut next_waypoint = text.pop_front().unwrap();

    // iterate over sequence and keep track of steps taken
    for waypoint in sequence.iter().cycle() {
        if *waypoint == next_waypoint {
            if let Some(next) = text.pop_front() {
                next_waypoint = next;
                steps += 1;
                continue;
            } else {
                break;
            }
        } else {
            steps += 1
        }
    }

    println!("Total steps: {}", steps);

    Ok(())
}

fn part_two(filename: &str) -> io::Result<()> {
    let sequence = ['r', 'o', 'y', 'g', 'b', 'v'];

    let mut instructions: HashMap<char, i32> = HashMap::new();
    for instruction in fs::read_to_string(filename)?
        .chars()
        .filter(|x| sequence.contains(x))
    {
        if let Some(key) = instructions.get_mut(&instruction) {
            *key += 1
        } else {
            instructions.insert(instruction, 1);
        }
    }

    let mut options: Vec<char> = sequence[1..]
        .iter()
        .filter(|x| instructions.contains_key(x))
        .rev()
        .copied()
        .collect();

    let mut steps = 0;
    let mut next_waypoint = 'r';

    for waypoint in sequence.iter().cycle() {
        if *waypoint == next_waypoint {
            let current_instruction = instructions.get_mut(&waypoint).unwrap();
            if *current_instruction > 0 {
                *current_instruction -= 1;
                steps += 1;
                continue;
            } else {
                if !options.is_empty() {
                    next_waypoint = options.remove(0);
                    *instructions.get_mut(&next_waypoint).unwrap() -= 1;
                    steps += 1;
                    continue;
                } else {
                    break;
                }
            }
        } else {
            steps += 1
        }
    }

    println!("Optimal steps: {}", steps);

    Ok(())
}
