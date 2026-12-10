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
                    set.insert(Point::new(col, row));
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
    grid.seek(SeekFrom::Start(0))
        .expect("Failed to reset BufReader.");
    let (row_length, _col_length) = get_grid_dimensions(grid);
    let mut count: u32 = 0;

    for point in &set {
        let (x, y) = (point.x, point.y);
        let max_offset: usize = row_length - x - 1;

        for offset in 1..=max_offset {
            let upper_right: Point = Point::new(x + offset, y);
            let lower_left: Point = Point::new(x, y + offset);
            let lower_right: Point = Point::new(x + offset, y + offset);

            if set.contains(&upper_right) && set.contains(&lower_left) && set.contains(&lower_right)
            {
                count += 1;
            }
        }
    }

    count
}

#[allow(dead_code)]
pub fn part_2(mut grid: BufReader<File>) -> u32 {
    let set: HashSet<Point> = grid_to_set(&mut grid);
    grid.seek(SeekFrom::Start(0))
        .expect("Failed to reset BufReader.");
    let (row_length, col_length) = get_grid_dimensions(grid);
    let mut count: u32 = 0;

    for point in &set {
        let max_primary_offset: usize = row_length - point.x - 1;
        let max_secondary_offset: usize = col_length - point.y - 1;

        for primary_offset in 1..=max_primary_offset {
            for secondary_offset in 1..=max_secondary_offset {
                let first: Point = Point::new(point.x + primary_offset, point.y + secondary_offset);
                let second: Point =
                    Point::new(first.x + secondary_offset, first.y - primary_offset);
                let third: Point =
                    Point::new(second.x - primary_offset, second.y - secondary_offset);

                if set.contains(&first) && set.contains(&second) && set.contains(&third) {
                    count += 1;
                }
            }
        }
    }

    count
}
