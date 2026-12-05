use std::error::Error;
use std::cmp::min;

const INPUT: &str = include_str!("../../inputs/day03.txt");

//Parsing is O(n)
fn parse(input: &str) -> Result<Vec<Vec<bool>>, Box<dyn Error>> {
    let input = input.trim();
    let rows: Vec<&str> = input.split('\n').collect();
    let mut output = vec![];
    for row in rows {
        let mut new_row: Vec<bool> = vec![];
        for c in row.chars() {
            new_row.push(
                match c {
                    '#' => true,
                    '.' => false,
                    '\n' => continue,
                    _ => return Err(format!("Invalid char {c}").into())
                }
            );
        }
        output.push(new_row);
    }

    Ok(output)
}

fn part1(input: &str) -> Result<i32, Box<dyn Error>> {
    // println!("{input}");
    let input = parse(input)?;
    let width = input[0].len();
    let mut square_count =  0;

    //Search for top left corners and increment...
    //Whenever one is part of a full square
    for (y, row) in Iterator::enumerate(input.iter()){
        for (x, is_tree) in Iterator::enumerate(row.iter()) {
            if !is_tree {continue;}
            //We have found a tree at (x, y), now check if it is the left corner of any squares
            //There are width - x - 1 possible squares, width 2-(width - x)
            let max_width = min(
                    width - x,
                    width - y
                );
            if max_width < 2 {break;}
            //Square size is the width of the square minus one
            for square_size in 1..max_width {
                // if x + square_size > width - 1 || y + square_size > width - 1 {break;}
                let bottom_row = input[y+square_size].clone();
                if  row[x+square_size] && //Top Right Corner
                    bottom_row[x] && //Bottom Left Corner
                    bottom_row[x+square_size] { //Bottom Right Corner
                    square_count += 1;
                }
            }
        }
    }

    Ok(square_count)
}

fn print_square(square: Vec<Vec<bool>>) -> () {
    for i in square {
        for j in i {
            if j {
                print!("#");
            } else {
                print!(".");
            }
        }
        println!();
    }
}

fn subsquare_count(sub: Vec<Vec<bool>>, square: Vec<Vec<bool>>) -> Result<i32, Box<dyn Error>> {
    let sub_width = sub[0].len();
    let square_width = square[0].len();
    let mut count = 0;
    for square_y in 0..square_width {
        for square_x in 0..square_width {
            let mut sub_matches = true;
            for sub_y in 0..sub_width {
                for sub_x in 0..sub_width {
                    //Error checking to break instead of constraining inputs
                    let check_row = match square.get(square_y+sub_y) {
                        Some(row) => row,
                        None => {sub_matches = false; break;}
                    };
                    let check_tile = match check_row.get(square_x+sub_x) {
                        Some(tile) => tile,
                        None => {sub_matches = false; break;}
                    };

                    if sub[sub_y][sub_x] && !check_tile {
                        sub_matches = false;
                        break;
                    }
                }
                if !sub_matches {break;}
            }
            if sub_matches {
                count += 1;
            }
        }
    }
    Ok(count)
}

fn gen_square(width: usize, top_left: (usize, usize), top_right: (usize, usize), bottom_left: (usize, usize), bottom_right: (usize, usize)) -> Result<Vec<Vec<bool>>, Box<dyn Error>> {
    let mut square: Vec<Vec<bool>> = vec![];
    //Initialize 2d vec to be false
    for _i in 0..width {
        let mut row: Vec<bool> = vec![];
        for _j in 0..width {
            row.push(false);
        }
        square.push(row);
    }
    square[top_left.1][top_left.0] = true;
    square[bottom_left.1][bottom_left.0] = true;
    square[top_right.1][top_right.0] = true;
    square[bottom_right.1][bottom_right.0] = true;

    Ok(square)
}

fn rotate_square(width: usize) -> Result<Vec<Vec<Vec<bool>>>, Box<dyn Error>> {
    if width < 2 { return Err("Invalid width to rotate".into()); }
    let width = width as usize;
    let mut output: Vec<Vec<Vec<bool>>> = vec![];
    //Pairs are x,y
    let mut top_left: (usize, usize) = (0,0);
    let mut top_right: (usize, usize) = (width-1,0);
    let mut bottom_left: (usize, usize) = (0,width-1);
    let mut bottom_right: (usize, usize) = (width-1,width-1);

    for _rot in 0..width-1 {
        let square: Vec<Vec<bool>> = gen_square(width, top_left, top_right, bottom_left, bottom_right)?;
        output.push(square);
        top_left.0 += 1;
        top_right.1 += 1;
        bottom_right.0 -= 1;
        bottom_left.1 -= 1;
    }

    Ok(output)
}


fn part2(input: &str) -> Result<i32, Box<dyn Error>> {
    let mut square_count = 0;
    let input = parse(input)?;
    // println!("input square:");
    // print_square(input.clone());
    let width = input[0].len();
    for rot_width in 2..=width {
        let possible_rots = rotate_square(rot_width)?;
        for candidate in possible_rots {
            // print_square(candidate.clone());
            let found = subsquare_count(candidate, input.clone())?;
            // dbg!(found);
            square_count += found;
        }
    }
    Ok(square_count)
}

fn main() -> Result<(), Box<dyn Error>>{
    println!("Part 1: {}", part1(INPUT)?);
    println!("Part 2: {}", part2(INPUT)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const ONE_SQUARE_EX1: &str = "#...#
.....
.....
.....
#...#";
    const ONE_SQUARE_EX2: &str =
".#..#
.....
.....
.#..#
.....";
    const ONE_SQUARE_EX3: &str = ".....
.....
.##..
.##..
.....";
    const ONE_SQUARE_EX4: &str = "#.###
.##.#
##.##
.#.#.
.##.#";
    const TWO_SQUARE_EX1: &str = "#..#
.##.
.##.
#..#";
    const TWO_SQUARE_EX2: &str = "#...#
.....
..#.#
.....
#.#.#";
    const TWO_SQUARE_EX3: &str = "#...#..
.......
..#...#
.......
#...#..
.......
..#...#";
    const TWO_SQUARE_EX4: &str = ".##..
.##.#
.....
#.##.
..##.";
    const FIVE_SQUARE: &str = "#.#.#
.....
#.#.#
.....
#.#.#";
    const THIRTY_SQUARE: &str = "#####
#####
#####
#####
#####";
    const P2_EX1: &str = "#...#
.....
.....
.....
#...#";
    const P2_EX2: &str = ".#...
....#
.....
#....
...#.";
    const P2_EX3: &str = "..#..
.....
#...#
.....
..#..";
    const P2_EX4: &str = "....#..
.......
#......
.......
......#
.......
..#....";
    const P2_EX5: &str = "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";
    const P2_EX6: &str = "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";
    const P2_EX7: &str = "#.###
.##.#
##.##
.#.#.
.##.#";
    const P2_EX8: &str = "#######
#######
#######
#######
#######
#######
#######";



    #[test]
    fn parse_test() -> Result<(), Box<dyn Error>> {
        assert_eq!(parse("#\n")?, vec![vec![true]]);
        assert_eq!(parse(".\n")?, vec![vec![false]]);
        assert_eq!(parse("##\n")?, vec![vec![true, true]]);
        assert_eq!(parse("#\n#\n")?, vec![vec![true], vec![true]]);
        assert_eq!(parse("##\n##\n")?, vec![vec![true, true], vec![true, true]]);
        assert_eq!(parse(ONE_SQUARE_EX1)?, vec![
            vec![true,  false, false, false, true,],
            vec![false, false, false, false, false],
            vec![false, false, false, false, false],
            vec![false, false, false, false, false],
            vec![true,  false, false, false, true]
        ]);
        Ok(())
    }

    #[test]
    fn one_square_ex1() -> Result<(), Box<dyn Error>> {
        assert_eq!(part1(ONE_SQUARE_EX1)?, 1);
        Ok(())
    }
    #[test]
    fn one_square_ex2() -> Result<(), Box<dyn Error>> {
        assert_eq!(part1(ONE_SQUARE_EX2)?, 1);
        Ok(())
    }
    #[test]
    fn one_square_ex3() -> Result<(), Box<dyn Error>> {
        assert_eq!(part1(ONE_SQUARE_EX3)?, 1);
        Ok(())
    }
    #[test]
    fn one_square_ex4() -> Result<(), Box<dyn Error>> {
        assert_eq!(part1(ONE_SQUARE_EX4)?, 1);
        Ok(())
    }
    #[test]
    fn two_square_ex1() -> Result<(), Box<dyn Error>> {
        assert_eq!(part1(TWO_SQUARE_EX1)?, 2);
        Ok(())
    }
    #[test]
    fn two_square_ex2() -> Result<(), Box<dyn Error>> {
        assert_eq!(part1(TWO_SQUARE_EX2)?, 2);
        Ok(())
    }
    #[test]
    fn two_square_ex3() -> Result<(), Box<dyn Error>> {
        assert_eq!(part1(TWO_SQUARE_EX3)?, 2);
        Ok(())
    }
    #[test]
    fn two_square_ex4() -> Result<(), Box<dyn Error>> {
        assert_eq!(part1(TWO_SQUARE_EX4)?, 2);
        Ok(())
    }
    #[test]
    fn five_square() -> Result<(), Box<dyn Error>> {
        assert_eq!(part1(FIVE_SQUARE)?, 5);
        Ok(())
    }
    #[test]
    fn thirty_square() -> Result<(), Box<dyn Error>> {
        assert_eq!(part1(THIRTY_SQUARE)?, 30);
        Ok(())
    }

    #[test]
    fn p2_backwards() -> Result<(), Box<dyn Error>>  {
        assert_eq!(part2(ONE_SQUARE_EX1)?, 1);
        assert_eq!(part2(ONE_SQUARE_EX2)?, 1);
        assert_eq!(part2(ONE_SQUARE_EX3)?, 1);
        // assert_eq!(part2(ONE_SQUARE_EX4)?, 1);
        assert_eq!(part2(TWO_SQUARE_EX1)?, 2);
        assert_eq!(part2(TWO_SQUARE_EX2)?, 2);
        // assert_eq!(part2(TWO_SQUARE_EX3)?, 2);
        // assert_eq!(part2(TWO_SQUARE_EX4)?, 2);
        assert_eq!(part2(FIVE_SQUARE)?, 6); //Non backwards this is just P2_EX5 but smaller
        // assert_eq!(part2(THIRTY_SQUARE)?, 30);
        Ok(())
    }
    #[test]
    fn p2_ex1_square() -> Result<(), Box<dyn Error>>  {
        assert_eq!(part2(P2_EX1)?, 1);
        Ok(())
    }
    #[test]
    fn p2_ex2_square() -> Result<(), Box<dyn Error>>  {
        assert_eq!(part2(P2_EX2)?, 1);
        Ok(())
    }
    #[test]
    fn p2_ex3_square() -> Result<(), Box<dyn Error>>  {
        assert_eq!(part2(P2_EX3)?, 1);
        Ok(())
    }
    #[test]
    fn p2_ex4_square() -> Result<(), Box<dyn Error>>  {
        assert_eq!(part2(P2_EX4)?, 1);
        Ok(())
    }
    #[test]
    fn p2_ex5_square() -> Result<(), Box<dyn Error>>  {
        assert_eq!(part2(P2_EX5)?, 6);
        Ok(())
    }
    #[test]
    fn p2_ex6_square() -> Result<(), Box<dyn Error>>  {
        assert_eq!(part2(P2_EX6)?, 6);
        Ok(())
    }
    #[test]
    fn p2_ex7_square() -> Result<(), Box<dyn Error>>  {
        assert_eq!(part2(P2_EX7)?, 5);
        Ok(())
    }
    #[test]
    fn p2_ex8_square() -> Result<(), Box<dyn Error>>  {
        assert_eq!(part2(P2_EX8)?, 196);
        Ok(())
    }

}
