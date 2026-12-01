use std::{collections::HashMap, fs};

fn part1(input: &str) -> u64 {
    ids_by_frequency(input).iter().rev().take(3).product()
}

fn part2(input: &str) -> u64 {
    ids_by_frequency(input).iter().take(3).product()
}

fn ids_by_frequency(input: &str) -> Vec<u64> {
    let ids = input.lines().map(|s| s.parse::<u64>().unwrap());

    let counts = ids.fold(HashMap::new(), |mut counts, w| {
        *counts.entry(w).or_insert(0) += 1;
        counts
    });

    let mut by_count: Vec<_> = counts.into_iter().collect();
    by_count.sort_by_key(|&(_id, count)| count);
    by_count.into_iter().map(|(id, _)| id).collect()
}

fn main() {
    let path = format!("data/{}.txt", env!("CARGO_BIN_NAME"));
    let input = fs::read_to_string(&path).unwrap_or_else(|_| panic!("missing {path}"));
    println!("part 1: {}", part1(&input));
    println!("part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
57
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
76
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 193050);
    }
}
