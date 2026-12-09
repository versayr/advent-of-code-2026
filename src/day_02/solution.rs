use std::collections::HashMap;

#[derive(Clone, Copy, Eq, Hash, PartialEq, Debug)]
enum Waypoint {
    R,
    O,
    Y,
    G,
    B,
    V,
}

impl Waypoint {
    fn index(self) -> u32 {
        match self {
            Waypoint::R => 0,
            Waypoint::O => 1,
            Waypoint::Y => 2,
            Waypoint::G => 3,
            Waypoint::B => 4,
            Waypoint::V => 5,
        }
    }

    fn from_char(ch: char) -> Self {
        match ch {
            'r' => Waypoint::R,
            'o' => Waypoint::O,
            'y' => Waypoint::Y,
            'g' => Waypoint::G,
            'b' => Waypoint::B,
            'v' => Waypoint::V,
            _ => panic!("Invalid char in instructions: {ch}."),
        }
    }

    fn from_index(index: u32) -> Self {
        match index % 6 {
            0 => Waypoint::R,
            1 => Waypoint::O,
            2 => Waypoint::Y,
            3 => Waypoint::G,
            4 => Waypoint::B,
            _ => Waypoint::V,
        }
    }
}

#[allow(dead_code)]
fn get_distance_traveled(curr: Waypoint, next: Waypoint) -> u32 {
    let curr = curr.index();
    let next = next.index();
    if curr < next {
        next - curr
    } else {
        6 - (curr - next)
    }
}

fn instructions_to_map(instructions: &str) -> HashMap<Waypoint, u32> {
    instructions
        .chars()
        .map(Waypoint::from_char)
        .fold(HashMap::new(), |mut map, waypoint| {
            *map.entry(waypoint).or_default() += 1;
            map
        })
}

#[allow(dead_code)]
pub fn part_1(instructions: &str) -> u32 {
    instructions.chars().fold(0, |distance, ch| {
        let curr = Waypoint::from_index(distance);
        let next = Waypoint::from_char(ch);
        distance + get_distance_traveled(curr, next)
    })
}

#[allow(dead_code)]
pub fn part_2(instructions: &str) -> u32 {
    let mut map: HashMap<Waypoint, u32> = instructions_to_map(instructions);
    let mut result: u32 = 0;
    let mut curr: Waypoint = Waypoint::R;

    while !map.is_empty() {
        let next = *map
            .keys()
            .max_by_key(|&&waypoint| get_distance_traveled(curr, waypoint))
            .expect("Map is empty.");

        result += get_distance_traveled(curr, next);
        curr = next;

        let remove_key = if let Some(count) = map.get_mut(&curr) {
            *count -= 1;
            *count == 0
        } else {
            false
        };

        if remove_key {
            map.remove(&curr);
        }
    }

    result
}
