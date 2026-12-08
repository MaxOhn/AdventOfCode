use std::cmp;

use aoc_rust::{Solution, SolutionType};
use eyre::Result;
use fxhash::{FxHashMap, FxHashSet};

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
    assert_eq!((x, y), (10222, 15567));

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
type Indices<'a> = FxHashMap<&'a str, usize>;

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
        let indices = self.indices();

        let n = indices.len();
        let m: usize = self.inner.values().map(Vec::len).sum();

        let mut mat = self.setup_matrix(n, m, &indices);
        let pivot_cols = Self::gaussian_elimination(&mut mat, n, m);

        let tx = indices[target];
        let row = pivot_cols.iter().position(|c| c == &Some(tx))?;

        let [.., x, y] = mat[row].as_slice() else {
            unreachable!()
        };

        Some((*x as i32, *y as i32))
    }

    fn indices(&self) -> Indices<'a> {
        let mut indices = Indices::default();

        let mut add_idx = |location: &'a str| {
            let len = indices.len();
            indices.entry(location).or_insert(len);
        };

        for (&location, relatives) in &self.inner {
            add_idx(location);

            for relative in relatives {
                match relative {
                    RelativeLocation::At(..) => {}
                    RelativeLocation::From(.., other) => {
                        add_idx(other);
                    }
                    RelativeLocation::Between(a, b) => {
                        add_idx(a);
                        add_idx(b);
                    }
                }
            }
        }

        indices
    }

    /// One row per relative: [locations | x | y].
    fn setup_matrix(&self, n: usize, m: usize, indices: &Indices) -> Vec<Vec<f64>> {
        let mut mat: Vec<Vec<f64>> = vec![vec![0.0; n + 2]; m];
        let mut iter = mat.iter_mut();

        for (&location, relatives) in &self.inner {
            let li = indices[location];

            for (relative, row) in relatives.iter().zip(iter.by_ref()) {
                match relative {
                    RelativeLocation::At(a, b) => {
                        row[li] = 1.0;
                        row[n] = *a as f64;
                        row[n + 1] = *b as f64;
                    }
                    RelativeLocation::From(dx, dy, other) => {
                        let oi = indices[other];

                        row[li] = 1.0;
                        row[oi] = -1.0;
                        row[n] = *dx as f64;
                        row[n + 1] = *dy as f64;
                    }
                    RelativeLocation::Between(a, b) => {
                        let ai = indices[a];
                        let bi = indices[b];

                        row[li] = 2.0;
                        row[ai] = -1.0;
                        row[bi] = -1.0;
                    }
                }
            }
        }

        mat
    }

    fn gaussian_elimination(mat: &mut [Vec<f64>], n: usize, m: usize) -> Vec<Option<usize>> {
        let mut pivot_col: Vec<Option<usize>> = vec![None; m];
        let mut rank: usize = 0;

        for col in 0..n {
            let Some(piv) = mat
                .iter()
                .enumerate()
                .skip(rank)
                .take(m)
                .find(|(_, row)| row[col] != 0.0)
                .map(|(r, _)| r)
            else {
                continue;
            };

            mat.swap(rank, piv);
            pivot_col[rank] = Some(col);

            let scale = mat[rank][col];

            for j in col..=n + 1 {
                mat[rank][j] /= scale;
            }

            for r in 0..m {
                if r == rank {
                    continue;
                }

                let f = mat[r][col];

                if f.abs() < f64::EPSILON {
                    continue;
                }

                for j in col..=n + 1 {
                    mat[r][j] -= f * mat[rank][j];
                }
            }

            rank += 1;

            if rank == m {
                break;
            }
        }

        pivot_col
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
