use aoc_rust::{Solution, SolutionType};
use eyre::Result;

pub fn run(input: &str) -> Result<Solution> {
    let mut lines = input.lines();
    let seed = lines.next().unwrap().trim_start_matches("Seed: ");

    let start: usize = lines
        .next()
        .unwrap()
        .trim_start_matches("Password start: ")
        .parse::<usize>()
        .unwrap()
        - 1;

    let length: usize = lines
        .next()
        .unwrap()
        .trim_start_matches("Password length: ")
        .parse()
        .unwrap();

    let p1 = part1(seed, start, length);
    let p2 = part2(seed, start, length);

    Ok(Solution::new().part1(p1).part2(p2))
}

fn part1(seed: &str, start: usize, length: usize) -> SolutionType {
    let dst_len = start + length;

    let mut password = Vec::with_capacity(dst_len);
    password.extend_from_slice(seed.as_bytes());

    let mut n = 1;

    while password.len() < dst_len {
        password.extend_from_within((n - 1)..(2 * n - 1));
        let len = password.len();
        password[len - n..].reverse();
        n += 1;
    }

    std::str::from_utf8(&password[start..][..length])
        .unwrap()
        .to_owned()
        .into()
}

fn part2(seed: &str, start: usize, length: usize) -> SolutionType {
    const OFFST: u64 = 100_000_000_000_000;

    let seed_len = seed.len() as u64;
    let start = start as u64 + OFFST;
    let mut password = Vec::with_capacity(length);

    for mut pw_idx in start..start + length as u64 {
        while pw_idx >= seed_len {
            let shifted_idx = pw_idx - seed_len + 1;
            let n = gaussian_ceil(shifted_idx);
            let diff_to_prev = shifted_idx - gaussian_sum(n - 1);
            pw_idx = 2 * n - 1 - diff_to_prev;
        }

        password.push(seed.as_bytes()[pw_idx as usize]);
    }

    String::from_utf8(password).unwrap().into()
}

fn gaussian_ceil(sum: u64) -> u64 {
    let n = gaussian_sum_rev(sum);

    if gaussian_sum(n) == sum { n } else { n + 1 }
}

fn gaussian_sum(n: u64) -> u64 {
    (n * (n + 1)) / 2
}

fn gaussian_sum_rev(sum: u64) -> u64 {
    (u64::isqrt(1 + 8 * sum) - 1) / 2
}
