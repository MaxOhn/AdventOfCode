use std::cmp;

use aoc_rust::{Solution, SolutionType};
use eyre::Result;
use fxhash::{FxHashMap, FxHashSet};
use nalgebra::{DMatrix, DVector};

pub fn run(input: &str) -> Result<Solution> {
    let lines = Lines::new(input.trim());
    let mut mapped = Mapped::default();

    let p1 = part1(&lines, &mut mapped);
    let p2 = part2(&lines);

    Ok(Solution::new().part1(p1).part2(p2))
}

fn part1<'a>(lines: &Lines<'a>, mapped: &mut Mapped<'a>) -> SolutionType {
    let mut seen = FxHashSet::default();
    let (x, y) = lines.pos_of("SHOVEL", mapped, &mut seen).unwrap();

    format!("{x},{y}").into()
}

fn part2(lines: &Lines<'_>) -> SolutionType {
    let (x, y) = lines.solve("X").unwrap();

    format!("{x},{y}").into()
}

const DEBUG: bool = false;

macro_rules! log {
    ( $( $tt:tt )* ) => {
        if DEBUG {
            println!($($tt)*);
        }
    }
}

type Unit = i32;
type Pos = (Unit, Unit);
type Mapped<'a> = FxHashMap<&'a str, Pos>;

struct Lines<'a> {
    inner: FxHashMap<&'a str, Vec<RelativeLocation<'a>>>,
}

impl<'a> Lines<'a> {
    fn new(input: &'a str) -> Self {
        let mut lines: FxHashMap<_, Vec<_>> = FxHashMap::default();

        for line in input.lines() {
            let (location, rest) = line.split_once(" is ").unwrap();
            let relative = RelativeLocation::new(rest);
            lines.entry(location).or_default().push(relative);
        }

        Self { inner: lines }
    }

    fn pos_of(
        &self,
        location: &'a str,
        mapped: &mut Mapped<'a>,
        seen: &mut FxHashSet<&'a str>,
    ) -> Option<Pos> {
        log!("Lines::pos_of {location}");

        if !seen.insert(location) {
            return None;
        }

        self.inner
            .get(location)?
            .iter()
            .find_map(|relative| relative.pos(location, self, mapped, seen))
    }

    fn solve(&self, target: &'a str) -> Option<Pos> {
        let mut idx_of: FxHashMap<&'a str, usize> = FxHashMap::default();

        let mut idx = |location: &'a str| -> usize {
            if let Some(&i) = idx_of.get(location) {
                i
            } else {
                let i = idx_of.len();
                idx_of.insert(location, i);

                i
            }
        };

        for (&location, relatives) in &self.inner {
            idx(location);

            for relative in relatives {
                match relative {
                    RelativeLocation::At(..) => {}
                    RelativeLocation::From(.., other) => {
                        idx(other);
                    }
                    RelativeLocation::Between(a, b) => {
                        idx(a);
                        idx(b);
                    }
                }
            }
        }

        let n = idx_of.len();
        let m: usize = self.inner.values().map(|relatives| relatives.len()).sum();

        // one row per relative: [coefs | rhs].
        let mut a_x = DMatrix::zeros(m, n);
        let mut a_y = DMatrix::zeros(m, n);
        let mut rhs_x = vec![0.0f64; m];
        let mut rhs_y = vec![0.0f64; m];
        let mut row = 0usize;

        for (&location, relatives) in &self.inner {
            let li = idx_of[location];

            for relative in relatives {
                match relative {
                    RelativeLocation::At(a, b) => {
                        a_x[(row, li)] = 1.0;
                        rhs_x[row] = *a as f64;
                        a_y[(row, li)] = 1.0;
                        rhs_y[row] = *b as f64;
                    }
                    RelativeLocation::From(dx, dy, other) => {
                        let oi = idx_of[other];

                        a_x[(row, li)] = 1.0;
                        a_x[(row, oi)] = -1.0;
                        rhs_x[row] = *dx as f64;
                        a_y[(row, li)] = 1.0;
                        a_y[(row, oi)] = -1.0;
                        rhs_y[row] = *dy as f64;
                    }
                    RelativeLocation::Between(a, b) => {
                        let ai = idx_of[a];
                        let bi = idx_of[b];

                        a_x[(row, li)] = 2.0;
                        a_x[(row, ai)] = -1.0;
                        a_x[(row, bi)] = -1.0;
                        a_y[(row, li)] = 2.0;
                        a_y[(row, ai)] = -1.0;
                        a_y[(row, bi)] = -1.0;
                    }
                };

                row += 1;
            }
        }

        let tx = idx_of[target];

        let rhs_x = DVector::from_vec(rhs_x);
        let x = a_x.svd(true, true).solve(&rhs_x, f64::EPSILON).ok()?[tx];

        let rhs_y = DVector::from_vec(rhs_y);
        let y = a_y.svd(true, true).solve(&rhs_y, f64::EPSILON).ok()?[tx];

        Some((x.round() as i32, y.round() as i32))
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
enum RelativeLocation<'a> {
    At(Unit, Unit),
    From(Unit, Unit, &'a str),
    Between(&'a str, &'a str),
}

impl<'a> RelativeLocation<'a> {
    fn new(s: &'a str) -> Self {
        if let Some(pos) = s.strip_prefix("at ") {
            let (x, y) = Self::parse_pos(pos.as_bytes());

            Self::At(x, y)
        } else if let Some((pos, relative)) = s.rsplit_once(" from ") {
            let (dx, dy) = Self::parse_pos_relative(pos.as_bytes());

            Self::From(dx, dy, relative)
        } else {
            let (a, b) = s[b"between ".len()..].split_once(" and ").unwrap();

            Self::Between(a, b)
        }
    }

    fn parse_pos(bytes: &[u8]) -> Pos {
        let mut a = 0;
        let mut b = 0;
        let mut curr = &mut a;

        for &byte in bytes {
            match byte {
                b',' => curr = &mut b,
                _ => *curr = *curr * 10 + (byte - b'0') as i32,
            }
        }

        (a, b)
    }

    fn parse_pos_relative(bytes: &[u8]) -> Pos {
        let mut a = 0;
        let mut b = 0;
        let mut curr = &mut a;
        let mut sign = 1;

        for &byte in bytes {
            match byte {
                b'+' => sign = 1,
                b'-' => sign = -1,
                b',' => {
                    *curr *= sign;
                    curr = &mut b;
                }
                _ => *curr = *curr * 10 + (byte - b'0') as i32,
            }
        }

        (a, b * sign)
    }

    fn pos(
        &self,
        dst: &'a str,
        lines: &Lines<'a>,
        mapped: &mut FxHashMap<&'a str, Pos>,
        seen: &mut FxHashSet<&'a str>,
    ) -> Option<Pos> {
        log!("RelativeLocation::pos {dst}");

        if let Some(&pos) = mapped.get(dst) {
            return Some(pos);
        }

        let pos = match self {
            RelativeLocation::At(a, b) => (*a, *b),
            RelativeLocation::From(dx, dy, location) => {
                let (x, y) = lines.pos_of(location, mapped, seen)?;

                (x + dx, y + dy)
            }
            RelativeLocation::Between(a, b) => {
                let (x1, y1) = lines.pos_of(a, mapped, seen)?;
                let (x2, y2) = lines.pos_of(b, mapped, seen)?;
                let x = cmp::min(x1, x2) + x1.abs_diff(x2) as i32 / 2;
                let y = cmp::min(y1, y2) + y1.abs_diff(y2) as i32 / 2;

                (x, y)
            }
        };

        mapped.insert(dst, pos);

        Some(pos)
    }
}
