use core::panic;
use std::{collections::HashSet, fs};

use itertools::{Itertools, repeat_n};

const COLORS: &[u8; 6] = b"roygbv";

fn matches(barcode: &[u8], candidate: &Vec<u8>) -> bool {
    if candidate.len() < barcode.len() {
        return false;
    }

    for (one, tother) in barcode.iter().zip(candidate) {
        match one {
            b'?' => (),
            _ => {
                if one != tother {
                    return false;
                }
            }
        }
    }

    true
}

fn check_instruction(s: Vec<u8>, barcode: &[u8]) -> bool {
    let mut repeated = vec![];

    loop {
        repeated.extend_from_slice(&s);

        if matches(barcode, &repeated) {
            return true;
        }

        if repeated.len() >= barcode.len() {
            break;
        }
    }

    false
}

fn number_of_instructions_brute(barcode: &str) -> usize {
    let len = barcode.len();
    let barcode_bytes = barcode.as_bytes();

    for i in 1..=len {
        for seq in repeat_n(COLORS.iter().copied(), i).multi_cartesian_product() {
            if check_instruction(seq, barcode_bytes) {
                return i;
            }
        }
    }

    panic!(
        "no instruction works: {:?}",
        String::from_utf8_lossy(barcode_bytes)
    )
}

fn rules(barcode: &[u8], instruction_length: usize) -> Vec<HashSet<u8>> {
    let all: HashSet<u8> = COLORS.iter().copied().collect();

    let mut ruleset: Vec<HashSet<u8>> = vec![all; instruction_length];

    for (j, color) in barcode.iter().enumerate() {
        // j is the number of steps in barcode
        // j mod len is the position in the instructino that would match
        match color {
            b'?' => (),
            color => ruleset[j % instruction_length].retain(|e| e == color),
        };
    }

    ruleset
}

fn number_of_instructions_good(barcode: &str) -> usize {
    let barcode_bytes = barcode.as_bytes();

    (1..=barcode.len())
        .find(|&i| rules(barcode_bytes, i).iter().all(|s| !s.is_empty()))
        .unwrap_or_else(|| {
            panic!(
                "no instruction works {:?}",
                String::from_utf8_lossy(barcode_bytes),
            )
        })
}

fn part1(input: &str) -> usize {
    input.lines().map(number_of_instructions_brute).sum()
}

fn part1_good(input: &str) -> usize {
    input.lines().map(number_of_instructions_good).sum()
}

fn part2(input: &str) -> usize {
    number_of_instructions_good(&input.replace('\n', ""))
}

fn main() {
    let path = format!("data/{}.txt", env!("CARGO_BIN_NAME"));
    let input = fs::read_to_string(&path).unwrap_or_else(|_| panic!("missing {path}"));
    println!("part 1: {}", part1(&input));
    println!("part 1 good: {}", part1_good(&input));
    println!("part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";

    #[test]
    fn part1_example() {
        assert_eq!(part1("rgbrgbrgbr"), 3);
        assert!(matches(b"?rv", &b"vrvr".to_vec()));
        assert!(matches(b"o??v???y", &b"ovyvoovyvo".to_vec()));
        assert_eq!(part1("o??v???y"), 5);
        assert!(matches(b"??bg?v??", &b"bvbgbvbg".to_vec()));
        assert_eq!(part1("??bg?v??"), 4);
        assert_eq!(part1("??b?????"), 1);
        assert_eq!(part1("br"), 2);
        assert_eq!(part1(EXAMPLE), 16);
        assert_eq!(part1_good(EXAMPLE), 16);
    }
}
