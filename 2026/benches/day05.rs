fn main() {
    divan::main();
}

const INPUT: &str = include_str!("../inputs/day05.txt");

#[divan::bench]
fn part1_first() -> i32 {
    aoc26::day05::part1(INPUT)
}

#[divan::bench]
fn part2_first() -> i32 {
    aoc26::day05::part2(INPUT)
}
