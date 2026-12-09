mod day_01;
mod day_02;
mod day_03;

#[cfg(test)]
mod tests {
    use std::{
        fs::{read_to_string, File},
        io::BufReader,
    };

    #[test]
    fn test_day_01() {
        use crate::day_01::solution::{part_1, part_2};
        let file = File::open("src/day_01/data").expect("No such file or directory.");
        let file = BufReader::new(file);

        let solution = part_1(file);
        // println!("solution_01 p1 result: {p1}");
        assert_eq!(solution, 261880080);

        let file = File::open("src/day_01/data").expect("No such file or directory.");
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
        println!("part 1 result: {solution}");
        // assert_eq!(solution, ???);

        let file = File::open("src/day_03/tests/one_square_0").expect("No such file or directory.");
        let grid = BufReader::new(file);
        assert_eq!(part_1(grid), 1);
        let file = File::open("src/day_03/tests/one_square_1").expect("No such file or directory.");
        let grid = BufReader::new(file);
        assert_eq!(part_1(grid), 1);
        let file = File::open("src/day_03/tests/one_square_2").expect("No such file or directory.");
        let grid = BufReader::new(file);
        assert_eq!(part_1(grid), 1);
        let file = File::open("src/day_03/tests/one_square_3").expect("No such file or directory.");
        let grid = BufReader::new(file);
        assert_eq!(part_1(grid), 1);

        let file =
            File::open("src/day_03/tests/two_squares_0").expect("No such file or directory.");
        let grid = BufReader::new(file);
        assert_eq!(part_1(grid), 2);
        let file =
            File::open("src/day_03/tests/two_squares_1").expect("No such file or directory.");
        let grid = BufReader::new(file);
        assert_eq!(part_1(grid), 2);
        let file =
            File::open("src/day_03/tests/two_squares_2").expect("No such file or directory.");
        let grid = BufReader::new(file);
        assert_eq!(part_1(grid), 2);
        let file =
            File::open("src/day_03/tests/two_squares_3").expect("No such file or directory.");
        let grid = BufReader::new(file);
        assert_eq!(part_1(grid), 2);

        let file = File::open("src/day_03/tests/five_squares").expect("No such file or directory.");
        let grid = BufReader::new(file);
        assert_eq!(part_1(grid), 5);

        let file =
            File::open("src/day_03/tests/thirty_squares").expect("No such file or directory.");
        let grid = BufReader::new(file);
        assert_eq!(part_1(grid), 30);

        let _solution = part_2();
    }
}
