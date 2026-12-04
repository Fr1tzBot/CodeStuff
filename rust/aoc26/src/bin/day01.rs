use std::error::Error;

const INPUT: &str = include_str!("../../inputs/day01.txt");

fn parse(input: &str) -> Result<Vec<i32>, Box<dyn Error>> {
    let lines = input.split("\n");
    let mut output : Vec<i32> = vec![];
    for num in lines {
        if num == "" {continue;}
        output.push(num.trim().parse()?);
    }
    Ok(output)
}

fn max(arr: Vec<(i32, i32)>) -> (usize, (i32, i32)) {
    let mut max = (-1, 0);
    let mut index: usize = usize::MAX;
    for c in Iterator::enumerate(arr.iter()) {
        if (c.1).1 > max.1 {
            max = *(c.1);
            index = c.0
        }
    }
    (index, max)
}

fn min(arr: Vec<(i32, i32)>) -> (usize, (i32, i32)) {
    let mut max = (-1, i32::MAX);
    let mut index: usize = usize::MAX;
    for c in Iterator::enumerate(arr.iter()) {
        if (c.1).1 < max.1 {
            max = *(c.1);
            index = c.0
        }
    }
    (index, max)
}

fn count(values: Vec<i32>) -> Vec<(i32, i32)> {
    //Pairs are (value, count)
    let mut count: Vec<(i32, i32)> = vec![];

    //First we count each value. This is O(n^2)
    for value in values {
        let mut new_value = true;
        for seen_val in &mut count {
            if seen_val.0 == value {
                seen_val.1 += 1;
                new_value = false;
                break;
            }
        }

        if new_value {
            count.push((value, 1));
        }
    }

    count
}

fn part1(input: Vec<i32>) -> i32 {
    //Pairs are (value, count)
    let mut val_count = count(input.clone());

    //Now we simply grab the top 3 counts
    let mut output = 1;
    for _i in 0..3 {
        let (index, max_pair) = max(val_count.clone());
        val_count.swap_remove(index);
        output *= max_pair.0;
    }

    output
}

fn part2(input: Vec<i32>) -> i32 {
    //Pairs are (value, count)
    let mut val_count = count(input.clone());

    //Now we simply grab the top 3 counts
    let mut output = 1;
    for _i in 0..3 {
        let (index, min_pair) = min(val_count.clone());
        val_count.swap_remove(index);
        output *= min_pair.0;
    }

    output
}

fn main() -> Result<(), Box<dyn Error>>{
    let input = parse(INPUT)?;
    println!("Part 1: {}", part1(input.clone()));
    println!("Part 2: {}", part2(input.clone()));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn p1() -> Result<(), Box<dyn Error>> {
        let input = parse(EXAMPLE)?;
        assert_eq!(part1(input), 186276);
        Ok(())
    }

    #[test]
    fn p2() -> Result<(), Box<dyn Error>> {
        let input = parse(EXAMPLE)?;
        assert_eq!(part2(input), 193050);
        Ok(())
    }
}
