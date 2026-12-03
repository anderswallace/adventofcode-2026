use std::collections::VecDeque;
use std::{
    fs,
    io::{self},
};

fn main() -> io::Result<()> {
    part_one("inputs/day02.txt")?;
    Ok(())
}

fn part_one(filename: &str) -> io::Result<()> {
    // read in the file and get all characters
    // iterate over the sequence of waypoints infinitely
    // keep track of steps made to next waypoint by iterating over movement program
    // once all moves have been accounted for, return the step count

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

    println!("{}", steps);

    Ok(())
}
