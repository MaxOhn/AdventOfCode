use std::mem;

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

fn part1(parsed: &Parsed) -> SolutionType {
    let edge_len = parsed.mapped.len().isqrt() as Unit;

    parsed.grid[&(edge_len / 2, edge_len / 2)].into()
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
}

impl Parsed {
    fn new(input: &str) -> Self {
        let lights = Lights::new(input);

        let mut grid: FxHashMap<Pos, Id> =
            FxHashMap::with_capacity_and_hasher(lights.len(), FxBuildHasher::new());

        let mut mapped: FxHashMap<Id, Pos> =
            FxHashMap::with_capacity_and_hasher(lights.len(), FxBuildHasher::new());

        let corner = lights.find_corner();
        grid.insert((0, 0), corner);
        mapped.insert(corner, (0, 0));
        let mut curr = corner;

        let mut dx: Unit = 1;
        let mut dy: Unit = 0;

        for _ in 0..4 {
            loop {
                let Some(next) = lights
                    .connections_to(curr)
                    .iter()
                    .filter(|&next| !mapped.contains_key(next) && lights.is_edge(*next))
                    .min_by_key(|&next| lights.len_for(*next))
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

                if lights.is_corner(next) {
                    dy = mem::replace(&mut dx, -dy);

                    break;
                }
            }
        }

        let dim = lights.len().isqrt();

        for y in 1..dim as Unit - 1 {
            for x in 1..dim as Unit - 1 {
                let above = lights.connections_to(grid[&(x, y - 1)]);
                let left = lights.connections_to(grid[&(x - 1, y)]);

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

        Self { grid, mapped }
    }
}

struct Lights {
    inner: FxHashMap<Id, Connected>,
}

type Connected = FxHashSet<Id>;

impl Lights {
    fn new(input: &str) -> Self {
        let mut wires = FxHashMap::<Id, Connected>::default();
        let mut buf = Vec::new();

        for instruction in input.lines() {
            let (light, list) = instruction.split_once('-').unwrap();
            let light = light.parse().unwrap();

            buf.extend(list.split(',').map(str::parse::<Id>).map(Result::unwrap));
            wires.entry(light).or_default().extend(&buf);

            for to in buf.drain(..) {
                wires.entry(to).or_default().insert(light);
            }
        }

        Self { inner: wires }
    }

    fn len(&self) -> usize {
        self.inner.len()
    }

    fn connections_to(&self, light: Id) -> &FxHashSet<Id> {
        &self.inner[&light]
    }

    fn len_for(&self, light: Id) -> usize {
        self.connections_to(light).len()
    }

    fn is_corner(&self, light: Id) -> bool {
        Self::is_corner_static(self.connections_to(light))
    }

    fn is_edge(&self, light: Id) -> bool {
        self.len_for(light) < 4
    }

    fn find_corner(&self) -> Id {
        self.inner
            .iter()
            .find(|(_, v)| Self::is_corner_static(v))
            .map(|(k, _)| *k)
            .unwrap()
    }

    fn is_corner_static(lights: &Connected) -> bool {
        lights.len() == 2
    }
}
