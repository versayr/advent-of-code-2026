use std::io::{BufRead, BufReader};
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

fn get_grid_details(grid: BufReader<File>) -> (HashSet<Point>, usize, usize) {
    let mut set = HashSet::new();
    let mut rows = 0;
    let mut cols = 0;

    for (row, line) in grid.lines().enumerate() {
        if let Ok(line) = line {
            if cols == 0 {
                cols = line.len();
            }
            for (col, ch) in line.chars().enumerate() {
                if ch == '#' {
                    set.insert(Point::new(col, row));
                }
            }
        }

        rows += 1;
    }

    (set, rows, cols)
}

#[allow(dead_code)]
pub fn part_1(grid: BufReader<File>) -> u32 {
    let (set, row_length, _col_length) = get_grid_details(grid);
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
pub fn part_2(grid: BufReader<File>) -> u32 {
    let (set, row_length, col_length) = get_grid_details(grid);
    let mut count: u32 = 0;

    for point in &set {
        let max_primary_offset: usize = row_length - point.x - 1;
        let max_secondary_offset: usize = col_length - point.y - 1;

        for primary_offset in 1..=max_primary_offset {
            for secondary_offset in 0..=max_secondary_offset {
                let first: Point = Point::new(point.x + primary_offset, point.y + secondary_offset);
                if primary_offset > first.y {
                    continue;
                }
                let second: Point =
                    Point::new(first.x + secondary_offset, first.y - primary_offset);
                if primary_offset > second.x || secondary_offset > second.y {
                    continue;
                }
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
