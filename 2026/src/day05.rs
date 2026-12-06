use std::mem;

use aoc_rust::{Solution, util::int_hasher::IntHasher};
use eyre::Result;
use fxhash::{FxBuildHasher, FxHashSet};

type HashSet<T> = std::collections::HashSet<T, IntHasher>;

pub fn run(input: &str) -> Result<Solution> {
    let input = input.trim();

    let p1 = part1_v6(input);
    let p2 = part2_v6(input);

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

pub fn part1_v6(input: &str) -> i32 {
    let buttons = Button::parse_all(input);

    let new_set = || FxHashSet::with_capacity_and_hasher(128, FxBuildHasher::new());
    let mut all = new_set();
    let mut curr = new_set();
    let mut next = new_set();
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
    let mut all = FxHashSet::with_capacity_and_hasher(1 << 13, FxBuildHasher::new());
    let mut curr = FxHashSet::with_capacity_and_hasher(1 << 13, FxBuildHasher::new());
    let mut next = FxHashSet::with_capacity_and_hasher(1 << 13, FxBuildHasher::new());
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

pub fn part2_v4(input: &str) -> i32 {
    let buttons = Button::parse_all(input);
    let mut all = FxHashSet::with_capacity_and_hasher(1 << 13, FxBuildHasher::new());
    let mut curr = FxHashSet::with_capacity_and_hasher(1 << 13, FxBuildHasher::new());
    let mut next = FxHashSet::with_capacity_and_hasher(1 << 13, FxBuildHasher::new());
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

pub fn part2_v5(input: &str) -> i32 {
    let buttons = Button::parse_all(input);

    let mut seen = FxHashSet::with_capacity_and_hasher(1 << 13, FxBuildHasher::new());
    let mut queue = [0; 10_000];

    let mut head = 0;
    let mut tail = 1;

    let mut sum = 0;

    while head < tail {
        let curr = queue[head];
        head += 1;

        for button in &buttons {
            let value = button.press(curr);

            if value < 10_000 && seen.insert(value) {
                queue[tail] = value;
                tail += 1;
                sum += value;
            }
        }
    }

    sum
}

pub fn part2_v6(input: &str) -> i32 {
    let buttons = Button::parse_all(input);

    let mut seen = [false; 10_000];
    let mut queue = [0; 10_000];

    seen[0] = true;
    let mut sum = 0;

    let mut head = 0;
    let mut tail = 1;

    while head < tail {
        let curr = queue[head];
        head += 1;

        for button in &buttons {
            let value = button.press(curr);

            if value < 10_000 && !seen[value as usize] {
                seen[value as usize] = true;
                sum += value;

                queue[tail] = value;
                tail += 1;
            }
        }
    }

    sum
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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

    fn parse_all(input: &str) -> Vec<Self> {
        let bytes = input.as_bytes();
        let mut buttons = Vec::new();
        let mut i = 0;

        while i < bytes.len() {
            while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                i += 1;
            }

            if i == bytes.len() {
                break;
            }

            let start = i;

            while i < bytes.len() && !bytes[i].is_ascii_whitespace() {
                i += 1;
            }

            buttons.push(Self::from_token(&bytes[start..i]));
        }

        buttons
    }

    fn from_token(token: &[u8]) -> Self {
        fn parse_i32(bytes: &[u8]) -> i32 {
            let mut i = 0;
            let mut neg = false;

            if let &[c, ..] = bytes {
                if c == b'-' {
                    neg = true;
                    i = 1;
                } else if c == b'+' {
                    i = 1;
                }
            }

            let mut v = 0_i32;

            for &c in &bytes[i..] {
                v = v * 10 + (c - b'0') as i32;
            }

            if neg { v.wrapping_neg() } else { v }
        }

        let mut start = 0;
        let mut end = token.len();

        while let [b'[', ..] = token[start..] {
            start += 1;
        }

        while let [.., b']'] = token[..end] {
            end -= 1;
        }

        let s = &token[start..end];

        if let &[first, ..] = s {
            if first == b'*' {
                return Self::Mul(parse_i32(&s[1..]));
            }

            if first == b'/' {
                return Self::Div(parse_i32(&s[1..]));
            }
        }

        if s == b"oct" {
            Self::Oct
        } else if s == b"bksp" {
            Self::Bsp
        } else if let Some(pos) = s.windows(2).skip(1).position(|w| w == b"->") {
            Self::Rep(parse_i32(&s[..pos]), parse_i32(&s[pos + 2..]))
        } else {
            Self::App(parse_i32(s))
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
}
