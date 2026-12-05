use std::collections::HashSet;
use std::{fs, io};

fn main() -> io::Result<()> {
    part_one("inputs/day03.txt")?;
    part_two("inputs/day03.txt")?;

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

fn find_squares(start_row: usize, start_column: usize, forest: &[Vec<char>]) -> i32 {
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

fn part_two(filename: &str) -> io::Result<()> {
    let mut squares = 0;
    let content = fs::read_to_string(filename)?;
    let trees: HashSet<(usize, usize)> = content
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.chars()
                .enumerate()
                .filter(|&(_, c)| c == '#')
                .map(move |(x, _)| (x, y))
        })
        .collect();

    let mut sorted_coordinates: Vec<(usize, usize)> = trees.iter().copied().collect();
    sorted_coordinates.sort_unstable_by_key(|&(x, y)| (y, x));

    for (i, &coordinate) in sorted_coordinates.iter().enumerate() {
        squares += find_squares_diagonal(coordinate, &trees, &sorted_coordinates[i + 1..]);
    }

    println!("Squares with rotation: {}", squares);

    Ok(())
}

fn find_squares_diagonal(
    start_tree: (usize, usize),
    trees: &HashSet<(usize, usize)>,
    search_area: &[(usize, usize)],
) -> i32 {
    // find diagonal using only trees to right and below starting coordinate
    // compute opposite diagonal from it and opposite position
    // check if there are trees there to form a square

    let mut squares = 0;

    for tree in search_area {
        if tree.0 <= start_tree.0 {
            continue;
        } else {
            let dx = tree.0 - start_tree.0;
            let dy = tree.1 - start_tree.1;
            // only subtract if value would not be negative
            if dy <= start_tree.0 {
                let diagonal = (start_tree.0 - dy, start_tree.1 + dx);

                if trees.contains(&diagonal) {
                    let new_diagonal = (diagonal.0 + dx, diagonal.1 + dy);
                    if trees.contains(&new_diagonal) {
                        squares += 1;
                    }
                }
            } else {
                continue;
            }
        }
    }

    squares
}
