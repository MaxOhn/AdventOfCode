use std::mem;

use aoc_rust::{Solution, util::int_hasher::IntHasher};
use eyre::Result;
use fxhash::{FxBuildHasher, FxHashSet};

type HashSet<T> = std::collections::HashSet<T, IntHasher>;

pub fn run(input: &str) -> Result<Solution> {
    let input = input.trim();

    let p1 = part1_v5(input);
    let p2 = part2_v3(input);

    Ok(Solution::new().part1(p1).part2(p2))
}

pub fn part1_v1(input: &str) -> i32 {
    let buttons: Vec<_> = input.split_ascii_whitespace().map(Button::new).collect();
    let mut all = HashSet::default();
    let mut curr = HashSet::default();
    let mut next = HashSet::default();
    curr.insert(0);

    for _ in 0..3 {
        for &n in &curr {
            for button in &buttons {
                next.insert(button.press(n));
            }
        }

        all.extend(curr.drain());
        mem::swap(&mut curr, &mut next);
    }

    all.extend(curr);

    all.into_iter().sum()
}

pub fn part1_v2(input: &str) -> i32 {
    let buttons: Vec<_> = input.split_ascii_whitespace().map(Button::new).collect();
    let mut all = HashSet::default();
    let mut curr = HashSet::default();
    let mut next = HashSet::default();
    curr.insert(0);
    all.insert(0);

    for _ in 0..3 {
        for n in curr.drain() {
            for button in &buttons {
                let res = button.press(n);

                if all.insert(res) {
                    next.insert(res);
                }
            }
        }

        curr.extend(next.drain());
    }

    all.into_iter().sum()
}

pub fn part1_v3(input: &str) -> i32 {
    let buttons: Vec<_> = input.split_ascii_whitespace().map(Button::new).collect();
    let mut all = FxHashSet::default();
    let mut curr = FxHashSet::default();
    let mut next = FxHashSet::default();
    curr.insert(0);

    for _ in 0..3 {
        for &n in &curr {
            for button in &buttons {
                next.insert(button.press(n));
            }
        }

        all.extend(curr.drain());
        mem::swap(&mut curr, &mut next);
    }

    all.extend(curr);

    all.into_iter().sum()
}

pub fn part1_v4(input: &str) -> i32 {
    let buttons: Vec<_> = input.split_ascii_whitespace().map(Button::new).collect();
    let mut all = HashSet::with_capacity_and_hasher(512, IntHasher);
    let mut curr = HashSet::with_capacity_and_hasher(512, IntHasher);
    let mut next = HashSet::with_capacity_and_hasher(512, IntHasher);
    curr.insert(0);

    for _ in 0..3 {
        for &n in &curr {
            for button in &buttons {
                next.insert(button.press(n));
            }
        }

        all.extend(curr.drain());
        mem::swap(&mut curr, &mut next);
    }

    all.extend(curr);

    all.into_iter().sum()
}

pub fn part1_v5(input: &str) -> i32 {
    let buttons: Vec<_> = input.split_ascii_whitespace().map(Button::new).collect();
    let mut all = FxHashSet::with_capacity_and_hasher(128, FxBuildHasher::new());
    let mut curr = FxHashSet::with_capacity_and_hasher(128, FxBuildHasher::new());
    let mut next = FxHashSet::with_capacity_and_hasher(128, FxBuildHasher::new());
    curr.insert(0);

    for _ in 0..3 {
        for &n in &curr {
            for button in &buttons {
                next.insert(button.press(n));
            }
        }

        all.extend(curr.drain());
        mem::swap(&mut curr, &mut next);
    }

    all.extend(curr);

    all.into_iter().sum()
}

pub fn part2_v1(input: &str) -> i32 {
    let buttons: Vec<_> = input.split_ascii_whitespace().map(Button::new).collect();
    let mut all = HashSet::default();
    let mut curr = HashSet::default();
    let mut next = HashSet::default();
    curr.insert(0);

    loop {
        for &n in &curr {
            for button in &buttons {
                let new = button.press(n);

                if new < 10_000 {
                    next.insert(new);
                }
            }
        }

        let before = all.len();
        all.extend(curr.drain());
        let after = all.len();

        if before == after {
            return all.into_iter().sum();
        }

        mem::swap(&mut curr, &mut next);
    }
}

pub fn part2_v2(input: &str) -> i32 {
    let buttons: Vec<_> = input.split_ascii_whitespace().map(Button::new).collect();
    let mut all = FxHashSet::default();
    let mut curr = FxHashSet::default();
    let mut next = FxHashSet::default();
    curr.insert(0);

    loop {
        for &n in &curr {
            for button in &buttons {
                let new = button.press(n);

                if new < 10_000 {
                    next.insert(new);
                }
            }
        }

        let before = all.len();
        all.extend(curr.drain());
        let after = all.len();

        if before == after {
            return all.into_iter().sum();
        }

        mem::swap(&mut curr, &mut next);
    }
}

pub fn part2_v3(input: &str) -> i32 {
    let buttons: Vec<_> = input.split_ascii_whitespace().map(Button::new).collect();
    let mut all = FxHashSet::with_capacity_and_hasher(1 >> 13, FxBuildHasher::new());
    let mut curr = FxHashSet::with_capacity_and_hasher(1 >> 13, FxBuildHasher::new());
    let mut next = FxHashSet::with_capacity_and_hasher(1 >> 13, FxBuildHasher::new());
    curr.insert(0);

    loop {
        for &n in &curr {
            for button in &buttons {
                let new = button.press(n);

                if new < 10_000 {
                    next.insert(new);
                }
            }
        }

        let before = all.len();
        all.extend(curr.drain());
        let after = all.len();

        if before == after {
            return all.into_iter().sum();
        }

        mem::swap(&mut curr, &mut next);
    }
}

#[derive(Clone, Debug)]
enum Button {
    App(i32),
    Mul(i32),
    Div(i32),
    Rep(i32, i32),
    Oct,
    Bsp,
}

impl Button {
    fn new(button: &str) -> Self {
        let s = button.trim_start_matches('[').trim_end_matches(']');

        if let Some(n) = s.strip_prefix('*') {
            Self::Mul(n.parse().unwrap())
        } else if let Some(n) = s.strip_prefix('/') {
            Self::Div(n.parse().unwrap())
        } else if s == "oct" {
            Self::Oct
        } else if s == "bksp" {
            Self::Bsp
        } else if let Some((from, to)) = s.split_once("->") {
            Self::Rep(from.parse().unwrap(), to.parse().unwrap())
        } else {
            Self::App(s.parse().unwrap())
        }
    }

    fn press(&self, curr: i32) -> i32 {
        match self {
            Button::App(n) => curr * 10 + n,
            Button::Mul(n) => curr * n,
            Button::Div(n) => curr / n,
            Button::Rep(from, to) => {
                if *from == 0 && curr == 0 {
                    return *to;
                }

                let mut n = curr;
                let mut shift = 1;
                let mut replaced = 0;

                while n > 0 {
                    let mut digit = n % 10;

                    if digit == *from {
                        digit = *to;
                    }

                    replaced += shift * digit;
                    n /= 10;
                    shift *= 10;
                }

                replaced
            }
            Button::Oct => {
                let mut n = curr;
                let mut shift = 1;
                let mut oct = 0;

                while n > 0 {
                    oct += shift * (n % 8);
                    n /= 8;
                    shift *= 10;
                }

                oct
            }
            Button::Bsp => curr / 10,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn button_app() {
        assert_eq!(Button::App(3).press(0), 3);
        assert_eq!(Button::App(3).press(3), 33);
    }

    #[test]
    fn button_mul() {
        assert_eq!(Button::Mul(11).press(0), 0);
        assert_eq!(Button::Mul(11).press(123), 1353);
    }

    #[test]
    fn button_div() {
        assert_eq!(Button::Div(7).press(118), 16);
        assert_eq!(Button::Div(7).press(16), 2);
    }

    #[test]
    fn button_replace() {
        assert_eq!(Button::Rep(1, 8).press(101), 808);
        assert_eq!(Button::Rep(0, 8).press(0), 8);
        assert_eq!(Button::Rep(1, 9).press(40), 40);
    }

    #[test]
    fn button_oct() {
        assert_eq!(Button::Oct.press(123), 173);
        assert_eq!(Button::Oct.press(173), 255);
        assert_eq!(Button::Oct.press(8), 10);
    }

    #[test]
    fn button_bksp() {
        assert_eq!(Button::Bsp.press(26), 2);
        assert_eq!(Button::Bsp.press(2), 0);
        assert_eq!(Button::Bsp.press(0), 0);
    }

    #[test]
    fn same_solution() {
        const INPUT: &str = include_str!("../inputs/day05.txt");

        assert_eq!(part1_v1(INPUT), part1_v2(INPUT));
        assert_eq!(part1_v1(INPUT), part1_v3(INPUT));
        assert_eq!(part1_v1(INPUT), part1_v4(INPUT));
        assert_eq!(part1_v1(INPUT), part1_v5(INPUT));

        assert_eq!(part2_v1(INPUT), part2_v2(INPUT));
        assert_eq!(part2_v1(INPUT), part2_v3(INPUT));
    }
}
