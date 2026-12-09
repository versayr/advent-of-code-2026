// brainstorm
// create struct for points with fields x and y
// create count variable
// convert input grid to hashset of points via iteration
// iterate through each point, checking if it is the top left point of a square by:
//  finding all points to its right in that row (any point with same_y and greater_x)
//  for each pair found this way:
//    calculate distance between the pair of points
//    check if there is a point in the set with:
//      same x
//      y = original point's y + distance
//    if both points of the pair have matching offset points:
//      increment count by 1
//
// return count

use std::io::{BufRead, BufReader, Seek, SeekFrom};
use std::{collections::HashSet, fs::File};

#[derive(Clone, Copy, Eq, Hash, PartialEq, Debug)]
struct Point {
    x: usize,
    y: usize,
}

impl Point {
    fn new(x: usize, y: usize) -> Self {
        Point { x, y }
    }
}

fn grid_to_set(grid: &mut BufReader<File>) -> HashSet<Point> {
    let mut set = HashSet::new();

    for (row, line) in grid.lines().enumerate() {
        if let Ok(line) = line {
            for (col, ch) in line.chars().enumerate() {
                if ch == '#' {
                    set.insert(Point::new(row, col));
                }
            }
        }
    }

    set
}

fn get_grid_dimensions(grid: BufReader<File>) -> (usize, usize) {
    let mut rows = 0;
    let mut cols = 0;

    for line in grid.lines() {
        let line = line.expect("");
        if cols == 0 {
            cols = line.len();
        }
        rows += 1;
    }

    (rows, cols)
}

#[allow(dead_code)]
pub fn part_1(mut grid: BufReader<File>) -> u32 {
    let set: HashSet<Point> = grid_to_set(&mut grid);
    grid.seek(SeekFrom::Start(0)).expect("Failed to reset BufReader.");
    let (row_length, col_length) = get_grid_dimensions(grid);
    let mut count: u32 = 0;

    for point in &set {
        let mut potential_corners: Vec<Point> = Vec::new();
        let (x, y) = (point.x, point.y);

        for potential in x..row_length {
            let corner: Point = Point::new(potential, y);
            if set.contains(&corner) {
                potential_corners.push(corner);
            }
        }
    }

    count
}

#[allow(dead_code)]
pub fn part_2() -> u32 {
    0
}
