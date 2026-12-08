use std::{collections::HashSet, fs, io};

// Possibilites:
// | A | *A | /A | A->B | oct | bksp |
#[derive(Debug)]
enum Button {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace(u64, u64),
    Octal,
    Backspace,
}

impl Button {
    fn press(&self, value: u64) -> u64 {
        match self {
            Button::Multiply(n) => value * n,
            Button::Divide(n) => value / n,
            Button::Backspace => value / 10,
            Button::Append(n) => {
                let mut start_val = value.to_string();
                start_val.push_str(&n.to_string());
                start_val.parse::<u64>().unwrap()
            }
            Button::Octal => format!("{:o}", value).parse::<u64>().unwrap(),
            Button::Replace(from, to) => value
                .to_string()
                .replace(&from.to_string(), &to.to_string())
                .parse::<u64>()
                .unwrap(),
        }
    }
}

fn main() -> io::Result<()> {
    part_one("inputs/day05.txt")?;
    part_two("inputs/day05.txt")?;

    Ok(())
}

fn part_one(filename: &str) -> io::Result<()> {
    let content = fs::read_to_string(filename)?;
    let buttons: Vec<_> = content
        .split_whitespace()
        .map(|x| x.trim_matches(['[', ']']))
        .map(|x| parse_button(x))
        .collect();

    let mut sum = 0;
    let mut nums: HashSet<u64> = HashSet::new();
    nums.insert(0);

    let mut starting_values: Vec<_> = nums.iter().copied().collect();

    // iterate over starting values and apply button presses to each, 3 times
    // return new set of starting values after each iteration to iterate on again
    for _i in 0..3 {
        starting_values = press_all_buttons(starting_values, &buttons, &mut nums);
    }

    // sum all unique values
    for num in nums.iter() {
        sum += num
    }

    println!("Sum of three button presses: {}", sum);

    Ok(())
}

fn part_two(filename: &str) -> io::Result<()> {
    let content = fs::read_to_string(filename)?;
    let buttons: Vec<_> = content
        .split_whitespace()
        .map(|x| x.trim_matches(['[', ']']))
        .map(|x| parse_button(x))
        .collect();

    let mut sum = 0;
    let mut nums: HashSet<u64> = HashSet::new();
    nums.insert(0);

    let mut starting_values: Vec<_> = nums.iter().copied().collect();

    let mut limit_reached = false;

    while limit_reached == false {
        (starting_values, limit_reached) =
            press_all_buttons_no_limit(starting_values, &buttons, &mut nums);
    }

    for num in nums.iter() {
        sum += num
    }

    println!("Sum of all possible numbers: {}", sum);

    Ok(())
}

fn press_all_buttons(
    start_val: Vec<u64>,
    buttons: &Vec<Button>,
    unique_nums: &mut HashSet<u64>,
) -> Vec<u64> {
    for val in start_val {
        for button in buttons {
            let candidate = button.press(val);
            if !unique_nums.contains(&candidate) {
                unique_nums.insert(candidate);
            }
        }
    }

    unique_nums.iter().copied().collect()
}

// return limit reached flag which signals that we should no longer look for unique values
fn press_all_buttons_no_limit(
    start_val: Vec<u64>,
    buttons: &Vec<Button>,
    unique_nums: &mut HashSet<u64>,
) -> (Vec<u64>, bool) {
    let mut limit_reached = true;

    for val in start_val {
        for button in buttons {
            let candidate = button.press(val);

            if candidate > 9999 {
                continue;
            }

            if !unique_nums.contains(&candidate) {
                unique_nums.insert(candidate);
                limit_reached = false;
            }
        }
    }

    (unique_nums.iter().copied().collect(), limit_reached)
}

fn parse_button(input: &str) -> Button {
    if let Some(n) = input.strip_prefix('*') {
        Button::Multiply(n.parse().unwrap())
    } else if let Some(n) = input.strip_prefix('/') {
        Button::Divide(n.parse().unwrap())
    } else if let Some((from, to)) = input.split_once("->") {
        Button::Replace(from.parse().unwrap(), to.parse().unwrap())
    } else {
        match input {
            "oct" => Button::Octal,
            "bksp" => Button::Backspace,
            n => Button::Append(n.parse().unwrap()),
        }
    }
}
