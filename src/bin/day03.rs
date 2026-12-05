use std::{fs, io};

fn main() -> io::Result<()> {
    part_one("inputs/day03.txt")?;

    Ok(())
}

fn part_one(filename: &str) -> io::Result<()> {
    let content = fs::read_to_string(filename)?;

    let matrix: Vec<Vec<char>> = content
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| line.chars().collect())
        .collect();

    let mut squares = 0;

    for column in 0..matrix.len() - 1 {
        for row in 0..matrix.len() - 1 {
            if matrix[row][column] == '#' {
                squares += find_squares(row, column, &matrix);
            }
        }
    }

    println!("Total squares: {}", squares);

    Ok(())
}

fn find_squares(start_row: usize, start_column: usize, forest: &Vec<Vec<char>>) -> i32 {
    // start (row, col) represents top left corner of square
    // search corners in square, increasing side length by 1 each iteration
    // until we reach the last possible corner

    let limit = forest.len() - start_row.max(start_column);

    let mut squares = 0;

    for n in 1..limit {
        let top_right = forest[start_row][start_column + n];
        let bottom_left = forest[start_row + n][start_column];
        let bottom_right = forest[start_row + n][start_column + n];

        if [top_right, bottom_left, bottom_right]
            .iter()
            .all(|&x| x == '#')
        {
            squares += 1;
        }
    }

    squares
}
