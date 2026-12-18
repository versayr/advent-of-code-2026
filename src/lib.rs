mod day_01;
mod day_02;
mod day_03;
mod day_04;

#[cfg(test)]
mod tests {
    use std::{
        fs::{read_to_string, File},
        io::BufReader,
    };

    #[test]
    fn test_day_01() {
        use crate::day_01::solution::{part_1, part_2};
        let base_directory = "src/day_01/";
        let file =
            File::open(format!("{}data", base_directory)).expect("No such file or directory.");
        let file = BufReader::new(file);

        let solution = part_1(file);
        // println!("solution_01 p1 result: {p1}");
        assert_eq!(solution, 261880080);

        let file =
            File::open(format!("{}data", base_directory)).expect("No such file or directory.");
        let file = BufReader::new(file);

        let solution = part_2(file);
        // println!("solution_01 p2 result: {p2}");
        assert_eq!(solution, 80366627);
    }

    #[test]
    fn test_day_02() {
        use crate::day_02::solution::{part_1, part_2};
        let instructions = read_to_string("src/day_02/data").expect("Failed to read day_02/data.");

        let solution = part_1(&instructions.trim());
        // println!("part_1 result: {solution}");
        assert_eq!(solution, 3769);
        assert_eq!(part_1("roygbv"), 11);
        assert_eq!(part_1("vbgyor"), 30);
        assert_eq!(part_1("vvvvvv"), 35);
        assert_eq!(part_1("obbvb"), 16);

        let solution = part_2(&instructions.trim());
        // println!("part_2 result: {}", part_2(&instructions.trim()));
        assert_eq!(solution, 6175);
        assert_eq!(part_2("rybryb"), 32);
        assert_eq!(part_2("vrvbvg"), 33);
        assert_eq!(part_2("groovyyoyo"), 55);
        assert_eq!(part_2("roygbvroygbvroygbv"), 103);
    }

    #[test]
    fn test_day_03() {
        use crate::day_03::solution::{part_1, part_2};
        let file = File::open("src/day_03/data").expect("No such file or directory.");
        let grid = BufReader::new(file);
        let solution = part_1(grid);
        // println!("part 1 result: {solution}");
        assert_eq!(solution, 366);

        let part_1_dir = "src/day_03/tests/part_1/";

        let file =
            File::open(format!("{part_1_dir}01_squares_00")).expect("No such file or directory.");
        let grid = BufReader::new(file);
        assert_eq!(part_1(grid), 1);
        let file =
            File::open(format!("{part_1_dir}01_squares_01")).expect("No such file or directory.");
        let grid = BufReader::new(file);
        assert_eq!(part_1(grid), 1);
        let file =
            File::open(format!("{part_1_dir}01_squares_02")).expect("No such file or directory.");
        let grid = BufReader::new(file);
        assert_eq!(part_1(grid), 1);
        let file =
            File::open(format!("{part_1_dir}01_squares_03")).expect("No such file or directory.");
        let grid = BufReader::new(file);
        assert_eq!(part_1(grid), 1);

        let file =
            File::open(format!("{part_1_dir}02_squares_00")).expect("No such file or directory.");
        let grid = BufReader::new(file);
        assert_eq!(part_1(grid), 2);
        let file =
            File::open(format!("{part_1_dir}02_squares_01")).expect("No such file or directory.");
        let grid = BufReader::new(file);
        assert_eq!(part_1(grid), 2);
        let file =
            File::open(format!("{part_1_dir}02_squares_02")).expect("No such file or directory.");
        let grid = BufReader::new(file);
        assert_eq!(part_1(grid), 2);
        let file =
            File::open(format!("{part_1_dir}02_squares_03")).expect("No such file or directory.");
        let grid = BufReader::new(file);
        assert_eq!(part_1(grid), 2);

        let file =
            File::open(format!("{part_1_dir}05_squares_00")).expect("No such file or directory.");
        let grid = BufReader::new(file);
        assert_eq!(part_1(grid), 5);

        let file =
            File::open(format!("{part_1_dir}30_squares_00")).expect("No such file or directory.");
        let grid = BufReader::new(file);
        assert_eq!(part_1(grid), 30);

        let file = File::open("src/day_03/data").expect("No such file or directory.");
        let grid = BufReader::new(file);
        let solution = part_2(grid);
        // println!("part 2 result: {solution}");
        assert_eq!(solution, 1696);

        let part_2_dir = "src/day_03/tests/part_2/";

        let file =
            File::open(format!("{part_2_dir}001_squares_00")).expect("No such file or directory.");
        let grid = BufReader::new(file);
        let solution = part_2(grid);
        assert_eq!(solution, 1);

        let file =
            File::open(format!("{part_2_dir}001_squares_01")).expect("No such file or directory.");
        let grid = BufReader::new(file);
        let solution = part_2(grid);
        assert_eq!(solution, 1);

        let file =
            File::open(format!("{part_2_dir}001_squares_02")).expect("No such file or directory.");
        let grid = BufReader::new(file);
        assert_eq!(part_2(grid), 1);

        let file =
            File::open(format!("{part_2_dir}001_squares_03")).expect("No such file or directory.");
        let grid = BufReader::new(file);
        assert_eq!(part_2(grid), 1);

        let file =
            File::open(format!("{part_2_dir}005_squares_00")).expect("No such file or directory.");
        let grid = BufReader::new(file);
        assert_eq!(part_2(grid), 5);

        let file =
            File::open(format!("{part_2_dir}006_squares_00")).expect("No such file or directory.");
        let grid = BufReader::new(file);
        assert_eq!(part_2(grid), 6);

        let file =
            File::open(format!("{part_2_dir}006_squares_01")).expect("No such file or directory.");
        let grid = BufReader::new(file);
        assert_eq!(part_2(grid), 6);

        let file =
            File::open(format!("{part_2_dir}196_squares_00")).expect("No such file or directory.");
        let grid = BufReader::new(file);
        assert_eq!(part_2(grid), 196);
    }

    #[test]
    fn test_day_04() {
        use crate::day_04::solution::{part_1, part_2};
        let file = File::open("src/day_04/data").expect("No such file or directory.");
        let solution = part_1(BufReader::new(file));
        // println!("Part 1 solution: {solution}");
        assert_eq!(solution, 7874);

        let file = File::open("src/day_04/tests/part_1/instructions_00")
            .expect("No such file or directory.");
        let solution = part_1(BufReader::new(file));
        assert_eq!(solution, 16);

        let file = File::open("src/day_04/data").expect("No such file or directory.");
        let solution = part_2(BufReader::new(file)).expect("");
        // println!("Part 2 solution: {solution}");
        assert_eq!(solution, 1772);

        let file = File::open("src/day_04/tests/part_2/instructions_00")
            .expect("No such file or directory.");
        let solution = part_2(BufReader::new(file)).expect("");
        assert_eq!(solution, 16);
    }
}
