#![allow(unused)]

use std::fs;

fn password_word(seed: &str, start: usize, length: usize) -> String {
    let result = password_string(seed, start + length);

    result[start - 1..start + length - 1].to_string()
}

fn password_string(seed: &str, length: usize) -> String {
    let mut result = seed.to_string();
    let mut n = 1;

    while result.len() < length {
        let s = n_at_n(&result, n);

        result.push_str(&s);

        n += 1
    }

    result
}

fn n_at_n(s: &str, n: usize) -> String {
    s[n - 1..n + n - 1].chars().rev().collect()
}

fn parse(input: &str) -> (&str, usize, usize) {
    let lines: Vec<&str> = input.lines().collect();
    let [first, second, third] = lines.as_slice() else {
        panic!("expected 3 lines, got {}", lines.len());
    };

    let Some((_, seed)) = first.split_once(": ") else {
        panic!("no seed")
    };
    let Some((_, pass_start)) = second.split_once(": ") else {
        panic!("no pass_start")
    };
    let Some((_, length)) = third.split_once(": ") else {
        panic!("no length")
    };

    (seed, pass_start.parse().unwrap(), length.parse().unwrap())
}

fn part1(input: &str) -> String {
    let (seed, pass_start, length) = parse(input);

    password_word(seed, pass_start, length)
}

fn part2(input: &str) -> String {
    let (seed, pass_start, length) = parse(input);

    password_word(seed, pass_start + 100000000000000, length)
}

fn main() {
    let path = format!("data/{}.txt", env!("CARGO_BIN_NAME"));
    let input = fs::read_to_string(&path).unwrap_or_else(|_| panic!("missing {path}"));
    println!("part 1: {}", part1(&input));
    // println!("part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
Seed: abcde
Password start: 60
Password length: 8
";

    #[test]
    fn part1_example() {
        assert_eq!(
            password_string("abcde", 68),
            "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc"
        );
        assert_eq!(part1(EXAMPLE), "dceacbed");
    }

    // #[test]
    // fn part2_example() {
    //     assert_eq!(part2(EXAMPLE), 0);
    // }
}
