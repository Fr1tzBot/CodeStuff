use std::error::Error;

const INPUT: &str = include_str!("../../inputs/day02.txt");
const PATTERN: &str = "roygbv";

fn dist(current: char, target: char) -> Result<i32, Box<dyn Error>>{
    let current: i32 = PATTERN.find(current).ok_or("Invalid Current Waypoint")? as i32;
    let target: i32= PATTERN.find(target).ok_or(format!("Invalid Targer Waypoint {target}"))? as i32;
    if target == current {
        return Ok(PATTERN.len() as i32);
    } else if target > current {
        return Ok(target - current);
    } else if target < current {
        return Ok( target + (PATTERN.len() as i32) - current )
    }
    Ok(0)
}

fn max_dist(from: char, to: Vec<char>) -> Result<(usize, char, i32), Box<dyn Error>> {
    let mut max: (usize, char, i32) = (0, 'x', -1);
    for i in Iterator::enumerate(to.into_iter()) {
        let dist = dist(from, i.1)?;
        if dist > max.2 {
            max.0 = i.0;
            max.1 = i.1;
            max.2 = dist;
        }
    }
    Ok(max)
}

fn part1(input: &str) -> Result<i32, Box<dyn Error>> {
    let input = input.trim();
    let mut current_position: char = 'r';
    let mut total_dist = 0;
    for next_waypoint in input.chars() {
        total_dist += dist(current_position, next_waypoint)?;
        current_position = next_waypoint;
    }
    Ok(total_dist)
}

fn part2(input: &str) -> Result<(String, i32), Box<dyn Error>> {
    let input = input.trim();
    let mut remaining_waypoints: Vec<char> = input.chars().collect();
    let mut output_program: Vec<char> = vec![];

    //Move the first value to the output based on its distance from r
    let best_waypoint = max_dist('r', remaining_waypoints.clone())?;
    remaining_waypoints.remove(best_waypoint.0);
    output_program.push(best_waypoint.1);

    //Move remaining characters over one by one,
    //Picking the furthest travel each time
    for _wp in 0..remaining_waypoints.len() {
        let best_waypoint = max_dist(
            *output_program.get(output_program.len()-1).ok_or("Index Error")?,
            remaining_waypoints.clone()
        )?;
        remaining_waypoints.remove(best_waypoint.0);
        output_program.push(best_waypoint.1);
    }

    let out: String = output_program.into_iter().collect();
    let len = part1(&out)?;
    Ok((out, len))
}

fn main() -> Result<(), Box<dyn Error>>{
    println!("Part 1: {}", part1(INPUT)?);
    println!("Part 2: {}", (part2(INPUT)?).1);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EX1: &str = "roygbv";
    const EX2: &str = "vbgyor";
    const EX3: &str = "vvvvvv";
    const EX4: (&str, &str) = ("vrvbvg", "rvvvbg");
    const EX5: &str = "groovyyoyo";
    const EX6: &str = "roygbvroygbvroygbv";
    const BONUS: &str = "rvvvbg";

    #[test]
    fn p1_ex1() -> Result<(), Box<dyn Error>> {
        assert_eq!(part1(EX1)?, 11);
        Ok(())
    }

    #[test]
    fn p1_ex2() -> Result<(), Box<dyn Error>> {
        assert_eq!(part1(EX2)?, 30);
        Ok(())
    }

    #[test]
    fn p1_ex3() -> Result<(), Box<dyn Error>> {
        assert_eq!(part1(EX3)?, 35);
        Ok(())
    }

    #[test]
    fn p1_bonus() -> Result<(), Box<dyn Error>> {
        assert_eq!(part1(BONUS)?, 33);
        Ok(())
    }

    #[test]
    fn p2_ex4() -> Result<(), Box<dyn Error>> {
        assert_eq!((part2(EX4.0)?), (EX4.1.to_string(), 33));
        Ok(())
    }

    #[test]
    fn p2_ex5() -> Result<(), Box<dyn Error>> {
        assert_eq!((part2(EX5)?).1, 55);
        Ok(())
    }

    #[test]
    fn p2_ex6() -> Result<(), Box<dyn Error>> {
        assert_eq!((part2(EX6)?).1, 103);
        Ok(())
    }
}
