use std::{collections::HashMap, fs};

const WAYPOINTS: &str = "roygbv";
const LEN: usize = WAYPOINTS.len();

fn index_of(s: char) -> Option<usize> {
    WAYPOINTS.chars().position(|elem| elem == s)
}

fn distance(from: char, to: char) -> usize {
    if from == to {
        LEN
    } else {
        let (Some(idx_from), Some(idx_to)) = (index_of(from), index_of(to)) else {
            panic!("invalid: from {} to {}", from, to);
        };

        (idx_to + LEN - idx_from) % LEN
    }
}

fn waypoints_by_count(input: &str) -> HashMap<char, usize> {
    input.chars().fold(HashMap::new(), |mut counts, w| {
        *counts.entry(w).or_insert(0) += 1;
        counts
    })
}

fn pop_dest(location: char, waypoints: &mut HashMap<char, usize>) -> Option<(char, usize)> {
    // Find the furthest destination, then delete, and return the (key, value)
    let destination = waypoints
        .keys()
        .copied()
        .max_by_key(|&destination| distance(location, destination))?;

    waypoints.remove_entry(&destination)
}

fn part1(input: &str) -> usize {
    let mut dist: usize = 0;
    let mut location = WAYPOINTS.chars().next().unwrap();

    for instruction in input.trim().chars() {
        dist += distance(location, instruction);
        location = instruction;
    }

    dist
}

fn part2(input: &str) -> usize {
    let mut by_count = waypoints_by_count(input.trim());
    let mut dist = 0;

    let mut location = WAYPOINTS.chars().next().unwrap();

    while let Some((destination, count)) = pop_dest(location, &mut by_count) {
        dist += distance(location, destination);
        dist += (count - 1) * LEN;
        location = destination;
    }

    dist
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
roygbv
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 11);
        assert_eq!(part1("obbvb"), 16);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2("rybryb"), 32);
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
