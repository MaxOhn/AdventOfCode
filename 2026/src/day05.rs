use aoc_rust::Solution;
use eyre::Result;
use fxhash::FxHashSet;

pub fn run(input: &str) -> Result<Solution> {
    let input = input.trim();

    let p1 = part1(input);
    let p2 = part2(input);

    Ok(Solution::new().part1(p1).part2(p2))
}

fn part1(input: &str) -> i32 {
    let buttons: Vec<_> = input.split_ascii_whitespace().map(Button::new).collect();
    let mut seen = FxHashSet::default();
    let mut next = FxHashSet::default();
    seen.insert(0);

    for _ in 0..3 {
        for &n in &seen {
            for button in &buttons {
                next.insert(button.press(n));
            }
        }

        seen.extend(next.drain());
    }

    seen.into_iter().sum()
}

fn part2(input: &str) -> i32 {
    let buttons: Vec<_> = input.split_ascii_whitespace().map(Button::new).collect();
    let mut seen = FxHashSet::default();
    let mut next = FxHashSet::default();
    seen.insert(0);

    loop {
        for &n in &seen {
            for button in &buttons {
                let new = button.press(n);

                if new < 10_000 {
                    next.insert(new);
                }
            }
        }

        let before = seen.len();
        seen.extend(next.drain());
        let after = seen.len();

        if before == after {
            break;
        }
    }

    seen.into_iter().sum()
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
            Button::App(n) => {
                if curr == 0 {
                    *n
                } else {
                    curr * 10 + n
                }
            }
            Button::Mul(n) => curr * n,
            Button::Div(n) => curr / n,
            Button::Rep(from, to) => {
                if curr == 0 && *from == 0 {
                    return *to;
                }

                let mut n = curr;
                let mut i = 0;
                let mut replaced = 0;

                while n > 0 {
                    let mut digit = n % 10;

                    if digit == *from {
                        digit = *to;
                    }

                    replaced += 10_i32.pow(i) * digit;
                    n /= 10;
                    i += 1;
                }

                replaced
            }
            Button::Oct => {
                let mut n = curr;
                let mut i = 0;
                let mut oct = 0;

                while n > 0 {
                    oct += 10_i32.pow(i) * (n % 8);
                    n /= 8;
                    i += 1;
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
