use std::collections::HashSet;
use std::error::Error;

const INPUT: &str = include_str!("../../inputs/day04.txt");

fn shortest_instruction_fast(instruction: &str) -> Result<usize, Box<dyn Error>> {
    let inst_vec: Vec<char> = instruction.chars().collect();
    for p in 2..=instruction.len() {
        let res = shorten_recursive(inst_vec.clone(), p);
        match res {
            Ok(shortened) => return Ok(shortened.len()),
            Err(e) => continue
        }
    }
    Ok(instruction.len())
}

fn shorten_recursive(inst_vec: Vec<char>, tree_width: usize) -> Result<Vec<char>, Box<dyn Error>> {
    //Collect info from the instruction:
    //Save instruction length for later
    let inst_len = inst_vec.len();
    let inst_str: String = inst_vec.iter().collect();

    //Char set is the list of unique chars in the pattern, all of which must be in a given guess
    let mut seen = HashSet::new();
    let mut char_set: Vec<char> = inst_vec
        .iter()
        .copied()
        .filter(|c| seen.insert(*c))
        .collect();

    let colors_char = vec!['r', 'o', 'y', 'g', 'b', 'v'];
    char_set.retain(|&x| colors_char.contains(&x));

    //Min length is the number of unique chars not counting ?s
    let char_set_len = char_set.len();
    match char_set_len {
        0 => return Ok(vec!['r']),
        1 => return Ok(vec![char_set[0]]),
        _ => (),
    }

    //Instructions without any repeating chars or ?s are solved and can't be shortened.
    if char_set_len == inst_len {
        return Err(format!("Instruction {inst_str} can't be shortened").into());
    }

    let mut branches: Vec<Vec<char>> = vec![vec![]; tree_width];
    let mut branch = 0;
    for c in &inst_vec {
        branches[branch].push(*c);
        branch += 1;
        if branch >= tree_width {
            branch = 0;
        }
    }

    let mut output = vec![' '; tree_width];
    for branch in 0..branches.len() {
        let out = shorten_recursive(branches[branch].clone(), tree_width)?;
        if out.len() > 1 || out.len() < 1 {
            return Err(format!("Instruction {inst_str} didn't shorten cleanly").into());
        }
        output[branch] = out[0];
    }

    Ok(output)
}

fn part1(input: &str) -> Result<usize, Box<dyn Error>> {
    let input: Vec<&str> = input.trim().split("\n").collect();
    // dbg!(&input);
    let mut instructions = 0;
    for i in input {
        // println!("Finding min instructions for {i}");
        instructions += shortest_instruction_fast(i)?;
    }
    Ok(instructions)
}

fn part2(input: &str) -> Result<usize, Box<dyn Error>> {
    let input = input.replace("\n", "");
    part1(&input)
}

fn main() -> Result<(), Box<dyn Error>> {
    println!("Part 1: {}", part1(INPUT)?);
    println!("Part 2: {}", part2(INPUT)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EX1: &str = "rgbrgbrgbr";
    const EX2: &str = "?rv";
    const EX3: &str = "o??v???y";
    const EX4: &str = "??bg?v??";
    const EX5: &str = "??b?????";
    const EX6: &str = "???";

    const EX7: &str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???\n";

    const EX8: &str = "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r";

    #[test]
    fn day4_ex1() -> Result<(), Box<dyn Error>> {
        assert_eq!(shortest_instruction_fast(EX1)?, 3);
        Ok(())
    }
    #[test]
    fn day4_ex2() -> Result<(), Box<dyn Error>> {
        assert_eq!(shortest_instruction_fast(EX2)?, 2);
        Ok(())
    }
    #[test]
    fn day4_ex3() -> Result<(), Box<dyn Error>> {
        assert_eq!(shortest_instruction_fast(EX3)?, 5);
        Ok(())
    }

    #[test]
    fn day4_ex4() -> Result<(), Box<dyn Error>> {
        assert_eq!(shortest_instruction_fast(EX4)?, 4);
        Ok(())
    }

    #[test]
    fn day4_ex5() -> Result<(), Box<dyn Error>> {
        assert_eq!(shortest_instruction_fast(EX5)?, 1);
        Ok(())
    }

    #[test]
    fn day4_ex6() -> Result<(), Box<dyn Error>> {
        assert_eq!(shortest_instruction_fast(EX6)?, 1);
        Ok(())
    }

    #[test]
    fn day4_ex7() -> Result<(), Box<dyn Error>> {
        assert_eq!(part1(EX7)?, 16);
        Ok(())
    }

    #[test]
    fn day4_input() -> Result<(), Box<dyn Error>> {
        assert_eq!(shortest_instruction_fast("ggr???o")?, 7);
        Ok(())
    }


    #[test]
    fn day4_ex8() -> Result<(), Box<dyn Error>> {
        assert_eq!(part2(EX8)?, 16);
        Ok(())
    }

    #[test]
    fn day4_part2() -> Result<(), Box<dyn Error>> {
        assert_eq!(part2(INPUT)?, 1749);
        Ok(())
    }
}
