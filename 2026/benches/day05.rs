use aoc26::day05;

fn main() {
    divan::main();
}

const INPUT: &str = include_str!("../inputs/day05.txt");

#[divan::bench_group]
mod part1 {
    use super::*;

    #[divan::bench]
    fn v1() -> i32 {
        day05::part1_v1(INPUT)
    }

    #[divan::bench]
    fn v2() -> i32 {
        day05::part1_v2(INPUT)
    }

    #[divan::bench]
    fn v3() -> i32 {
        day05::part1_v3(INPUT)
    }

    #[divan::bench]
    fn v4() -> i32 {
        day05::part1_v4(INPUT)
    }

    #[divan::bench]
    fn v5() -> i32 {
        day05::part1_v5(INPUT)
    }

    #[divan::bench]
    fn v6() -> i32 {
        day05::part1_v6(INPUT)
    }
}

#[divan::bench_group]
mod part2 {
    use super::*;

    #[divan::bench]
    fn v1() -> i32 {
        day05::part2_v1(INPUT)
    }

    #[divan::bench]
    fn v2() -> i32 {
        day05::part2_v2(INPUT)
    }

    #[divan::bench]
    fn v3() -> i32 {
        day05::part2_v3(INPUT)
    }

    #[divan::bench]
    fn v4() -> i32 {
        day05::part2_v4(INPUT)
    }

    #[divan::bench]
    fn v5() -> i32 {
        day05::part2_v5(INPUT)
    }

    #[divan::bench]
    fn v6() -> i32 {
        day05::part2_v6(INPUT)
    }
}
