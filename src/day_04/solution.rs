use std::fs::File;
use std::io::{BufRead, BufReader, Error};

// create example instructions set
// start with single char
// iterate through chars of string
// check if instructions[idx] % example.length is compatible
// return length of smallest discovered instruction set
//
// start with charset of length 1
// get first char at matching offset with non-? char
//
// try all matching indices to see if it's a fit
// if not, try next char
// if no set of chars at current length will work, try length +1
//
// if no subset is found, return length of input
// else, return length of subset
fn minimum_instructions(instructions: &str) -> u32 {
    let chars: Vec<char> = instructions.chars().collect();

    'current: for i in 1..chars.len() {
        for j in 0..i {
            let mut k = j;
            while k < chars.len() && chars[k] == '?' {
                k += i;
            }

            if k >= chars.len() {
                continue;
            }

            let ch = chars[k];

            k += i;

            while k < chars.len() {
                if chars[k] != '?' && chars[k] != ch {
                    continue 'current;
                }

                k += i;
            }
        }
        return u32::try_from(i).expect("Failed to convert usize to u32.");
    }

    u32::try_from(chars.len()).expect("Failed to convert usize to u32.")
}

// fn concatenate(lines: BufReader<File>) -> String {
//     lines.lines().collect()
// }

#[allow(dead_code)]
pub fn part_1(instructions: BufReader<File>) -> u32 {
    instructions
        .lines()
        .map_while(Result::ok)
        .map(|line| minimum_instructions(&line))
        .sum()
}

#[allow(dead_code)]
pub fn part_2(instructions: BufReader<File>) -> Result<u32, Error> {
    let instructions = instructions
        .lines()
        .collect::<Result<Vec<String>, _>>()?
        .iter()
        .map(|line| line.trim())
        .collect::<String>();

    Ok(minimum_instructions(&instructions))
}
