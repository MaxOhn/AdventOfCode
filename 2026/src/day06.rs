use std::{cmp, mem};

use aoc_rust::{Solution, SolutionType};
use eyre::Result;
use fxhash::{FxBuildHasher, FxHashMap, FxHashSet};

pub fn run(input: &str) -> Result<Solution> {
    let input = input.trim();
    let parsed = Parsed::new(input);

    let p1 = part1(&parsed);
    let p2 = part2(parsed);

    Ok(Solution::new().part1(p1).part2(p2))
}

type Id = i16;
type Unit = i8;
type Pos = (Unit, Unit);

fn part1(Parsed { grid, dim, .. }: &Parsed) -> SolutionType {
    grid[&(*dim as Unit / 2, *dim as Unit / 2)].into()
}

fn part2(parsed: Parsed) -> SolutionType {
    let Parsed { mut mapped, .. } = parsed;

    const N1X: Unit = 47;
    const N1Y: Unit = 30;
    const N2X: Unit = 29;
    const N2Y: Unit = 59;
    const N3X: Unit = 56;
    const N3Y: Unit = 35;

    let (nx1, ny1) = mapped[&1];
    let dx1 = N1X - nx1;
    let dy1 = N1Y - ny1;

    for (x, y) in mapped.values_mut() {
        *x += dx1;
        *y += dy1;
    }

    let (nx2, ny2) = mapped[&2];
    let (nx3, ny3) = mapped[&3];
    let (tx2, ty2) = (N2X - N1X, N2Y - N1Y);
    let (tx3, ty3) = (N3X - N1X, N3Y - N1Y);

    let mut flipped = false;
    let mut rotated = 0;

    'outer: for flip in [false, true] {
        let mut v2 = (nx2 - N1X, ny2 - N1Y);
        let mut v3 = (nx3 - N1X, ny3 - N1Y);

        if flip {
            v2 = (v2.0, -v2.1);
            v3 = (v3.0, -v3.1);
        }

        for r in 0..=3 {
            if v2 == (tx2, ty2) && v3 == (tx3, ty3) {
                flipped = flip;
                rotated = r;

                break 'outer;
            }

            v2 = (-v2.1, v2.0);
            v3 = (-v3.1, v3.0);
        }
    }

    for (x, y) in mapped.values_mut() {
        let mut v = (*x - N1X, *y - N1Y);

        if flipped {
            v = (v.0, -v.1);
        }

        for _ in 0..rotated {
            v = (-v.1, v.0);
        }

        *x = N1X + v.0;
        *y = N1Y + v.1;
    }

    let (x, y) = mapped[&2026];

    format!("{x},{y}").into()
}

struct Parsed {
    grid: FxHashMap<Pos, Id>,
    mapped: FxHashMap<Id, Pos>,
    dim: usize,
}

impl Parsed {
    fn new(input: &str) -> Self {
        let mut wires = FxHashMap::<Id, FxHashSet<Id>>::default();

        for instruction in input.lines() {
            let (light, list) = instruction.split_once('-').unwrap();
            let light = light.parse().unwrap();

            let lights: Vec<_> = list
                .split(',')
                .map(str::parse)
                .map(Result::unwrap)
                .collect();

            wires.entry(light).or_default().extend(&lights);

            for to in lights {
                wires.entry(to).or_default().insert(light);
            }
        }

        let mut grid: FxHashMap<Pos, Id> =
            FxHashMap::with_capacity_and_hasher(wires.len(), FxBuildHasher::new());

        let mut mapped: FxHashMap<Id, Pos> =
            FxHashMap::with_capacity_and_hasher(wires.len(), FxBuildHasher::new());

        let (&corner, _) = wires.iter().find(|(_, v)| v.len() == 2).unwrap();

        grid.insert((0, 0), corner);
        mapped.insert(corner, (0, 0));
        let mut curr = corner;

        let mut dx: Unit = 1;
        let mut dy: Unit = 0;

        let mut dim: usize = 0;

        for _ in 0..4 {
            loop {
                let all_next = &wires[&curr];

                let Some(next) = all_next
                    .iter()
                    .filter(|next| !mapped.contains_key(next) && wires[next].len() < 4)
                    .min_by_key(|next| wires[next].len())
                    .copied()
                else {
                    break;
                };

                let (cx, cy) = mapped[&curr];
                let nx = cx + dx;
                let ny = cy + dy;

                grid.insert((nx, ny), next);
                mapped.insert(next, (nx, ny));
                curr = next;

                dim = cmp::max(dim, nx as usize + 1);

                if wires[&next].len() == 2 {
                    dy = mem::replace(&mut dx, -dy);

                    break;
                }
            }
        }

        for y in 1..dim as Unit - 1 {
            for x in 1..dim as Unit - 1 {
                let above = &wires[&grid[&(x, y - 1)]];
                let left = &wires[&grid[&(x - 1, y)]];

                let next = above
                    .intersection(left)
                    .filter(|n| !mapped.contains_key(n))
                    .next()
                    .copied()
                    .unwrap();

                grid.insert((x, y), next);
                mapped.insert(next, (x, y));
            }
        }

        Self { grid, mapped, dim }
    }
}
