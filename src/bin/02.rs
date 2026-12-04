advent_of_code::solution!(2);

pub fn part_one(input: &str) -> Option<u64> {
    Some(
        input
            .chars()
            .filter_map(|c| match c {
                'r' => Some(0),
                'o' => Some(1),
                'y' => Some(2),
                'g' => Some(3),
                'b' => Some(4),
                'v' => Some(5),
                _ => None,
            })
            .fold(u64::MIN, |distance, color| {
                let pos = distance % 6;
                let next_step = (color + 6 - pos) % 6;
                distance + (if next_step == 0 { 6 } else { next_step })
            }),
    )
}

pub fn part_two(input: &str) -> Option<u64> {
    // create an array of counts for each color
    let mut counts = [0u64; 6];
    for char in input.chars() {
        if let Some(index) = match char {
            'r' => Some(0),
            'o' => Some(1),
            'y' => Some(2),
            'g' => Some(3),
            'b' => Some(4),
            'v' => Some(5),
            _ => None,
        } {
            counts[index] += 1;
        }
    }

    let mut distance = 0;
    let mut last_0_count = 0;
    for i in (1..=6).rev() {
        distance += counts[i % 6] * 6;
        last_0_count = if counts[i % 6] == 0 {
            last_0_count + 1
        } else {
            0
        };
    }

    Some(distance - (5 - last_0_count))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    fn test_part_one(
        #[files("data/examples/02-1-*.txt")]
        #[mode = str]
        example: &str,
    ) {
        let (text, output) = example
            .trim()
            .split_once(' ')
            .expect("example should be '<input> <output>'");
        let expected: u64 = output.trim().parse().expect("output should be a u64");
        assert_eq!(
            part_one(&format!("{text}\n")),
            Some(expected),
            "\n input: {text}"
        );
    }

    #[rstest]
    fn test_part_two(
        #[files("data/examples/02-2-*.txt")]
        #[mode = str]
        example: &str,
    ) {
        let (text, output) = example
            .trim()
            .split_once(' ')
            .expect("example should be '<input> <output>'");
        let expected: u64 = output.trim().parse().expect("output should be a u64");
        assert_eq!(
            part_two(&format!("{text}\n")),
            Some(expected),
            "\n input: {text}"
        );
    }
}
