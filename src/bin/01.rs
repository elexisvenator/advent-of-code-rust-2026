use std::collections::HashMap;

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    let counts = input.lines().filter(|line| !line.is_empty()).fold(
        HashMap::new(),
        |mut hashmap: HashMap<&str, u64>, n| {
            *hashmap.entry(n).or_default() += 1;
            hashmap
        },
    );

    let mut counts = Vec::from_iter(counts.into_iter());
    counts.sort_by_key(|(_, count)| u64::MAX - *count);
    // take first three values
    let top_three = &counts[..3];
    return Some(top_three.iter().fold(1, |acc, (id, _)| {
        acc * id.parse::<u64>().expect("id should be a u64")
    }));
}

pub fn part_two(input: &str) -> Option<u64> {
    let counts = input.lines().filter(|line| !line.is_empty()).fold(
        HashMap::new(),
        |mut hashmap: HashMap<&str, u64>, n| {
            *hashmap.entry(n).or_default() += 1;
            hashmap
        },
    );

    let mut counts = Vec::from_iter(counts.into_iter());
    counts.sort_by_key(|(_, count)| *count);
    // take first three values
    let top_three = &counts[..3];
    return Some(top_three.iter().fold(1, |acc, (id, _)| {
        acc * id.parse::<u64>().expect("id should be a u64")
    }));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
