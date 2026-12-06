use aoc_rust::{Solution, SolutionType};
use eyre::Result;

pub fn run(input: &str) -> Result<Solution> {
    let input = input.trim();

    let p1 = part1(input);
    let p2 = part2(input);

    Ok(Solution::new().part1(p1).part2(p2))
}

fn part1(input: &str) -> SolutionType {
    todo!()
}

fn part2(input: &str) -> SolutionType {
    todo!()
}
