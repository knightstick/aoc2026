#![allow(unused_variables)]
#![allow(dead_code)]

use std::{
    collections::{HashMap, HashSet},
    fs,
};

#[derive(Debug)]
struct LightInput {
    id: u32,
    connections: Vec<u32>,
}

type Input = Vec<LightInput>;

type Grid = HashMap<u32, HashSet<u32>>;

fn parse_line(l: &str) -> LightInput {
    let Some((id, constr)) = l.split_once("-") else {
        panic!("bad light line")
    };

    let connections: Vec<u32> = constr.split(",").map(|s| s.parse().unwrap()).collect();

    LightInput {
        id: id.parse().unwrap(),
        connections,
    }
}

fn parse_input(input: &str) -> Input {
    input.lines().map(parse_line).collect()
}

fn walk_input(input_list: &Vec<LightInput>) -> HashMap<u32, HashSet<u32>> {
    let mut result: HashMap<u32, HashSet<u32>> = HashMap::new();

    for LightInput { id, connections } in input_list {
        for conn in connections {
            // "Doubly link" so that each light can count its connections
            result.entry(*id).or_default().insert(*conn);
            result.entry(*conn).or_default().insert(*id);
        }
    }

    result
}

fn find_middle(grid: &mut Grid) {
    while grid.len() > 1 {
        // Get all elems with < 4 connections
        let edge_lights: Vec<_> = grid
            .iter()
            .filter(|&(&k, conns)| conns.len() < 4)
            .map(|(&k, v)| k)
            .collect();

        if edge_lights.is_empty() {
            panic!("run out of edges")
        }

        // Remove all the edges
        for edge in edge_lights {
            grid.remove(&edge);
            // Remove the now-missing light from all conns
            for conns in grid.values_mut() {
                conns.remove(&edge);
            }
        }
    }
}

fn part1(input: &str) -> u32 {
    let input_list = parse_input(input);
    let mut grid: Grid = walk_input(&input_list);

    find_middle(&mut grid);

    let keys: Vec<&u32> = grid.keys().collect();

    let [four] = keys.as_slice() else {
        panic!("too many fours")
    };

    **four
}

fn part2(input: &str) -> u64 {
    todo!()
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
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 6);
    }

    // #[test]
    // fn part2_example() {
    //     assert_eq!(part2(EXAMPLE), 0);
    // }
}
