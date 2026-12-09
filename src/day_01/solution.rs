use std::{
    collections::HashMap,
    fs::File,
    io::{BufRead, BufReader},
};

#[allow(dead_code)]
fn get_three_most_common_ids(file: BufReader<File>) -> Vec<u32> {
    let mut map: HashMap<u32, usize> = HashMap::new();

    for (index, line) in file.lines().enumerate() {
        let line = line.unwrap_or_else(|_| panic!("Failed to read line ${index}"));
        let number = line
            .trim()
            .parse()
            .unwrap_or_else(|_| panic!("Failed to parse line ${index} as number"));

        map.entry(number)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }

    let mut counts: Vec<_> = map.iter().collect();
    counts.sort_by(|a, b| a.1.cmp(b.1).reverse());
    let result: Vec<u32> = counts.iter().map(|(x, _)| **x).collect();
    result[0..=2].to_vec()
}

#[allow(dead_code)]
fn get_three_least_common_ids(file: BufReader<File>) -> Vec<u32> {
    let mut map: HashMap<u32, usize> = HashMap::new();

    for (index, line) in file.lines().enumerate() {
        let line = line.unwrap_or_else(|_| panic!("Failed to read line ${index}"));
        let number = line
            .trim()
            .parse()
            .unwrap_or_else(|_| panic!("Failed to parse line ${index} as number"));

        map.entry(number)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }

    let mut counts: Vec<_> = map.iter().collect();
    counts.sort_by(|a, b| a.1.cmp(b.1));
    let result: Vec<u32> = counts.iter().map(|(x, _)| **x).collect();
    result[0..=2].to_vec()
}

#[allow(dead_code)]
pub fn part_1(file: BufReader<File>) -> u32 {
    get_three_most_common_ids(file).iter().product()
}

#[allow(dead_code)]
pub fn part_2(file: BufReader<File>) -> u32 {
    get_three_least_common_ids(file).iter().product()
}
