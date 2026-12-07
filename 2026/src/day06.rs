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
    let d = parsed.mapped.len().isqrt() as Unit / 2;

    parsed.grid[&(d, d)].into()
}

fn part2(parsed: Parsed) -> SolutionType {
    const N1: Pos = (47, 30);
    const N2: Pos = (29, 59);
    const N3: Pos = (56, 35);

    let sub = |(ax, ay): Pos, (bx, by): Pos| (ax - bx, ay - by);

    let p1 = parsed.mapped[&1];
    let p2 = parsed.mapped[&2];
    let p3 = parsed.mapped[&3];
    let p2026 = parsed.mapped[&2026];

    let (t2, t3) = (sub(N2, N1), sub(N3, N1));

    let mut flipped = false;
    let mut rotated = 0;

    'outer: for flip in [false, true] {
        let mut v2 = sub(p2, p1);
        let mut v3 = sub(p3, p1);

        if flip {
            v2 = (v2.0, -v2.1);
            v3 = (v3.0, -v3.1);
        }

        for r in 0..=3 {
            if v2 == t2 && v3 == t3 {
                flipped = flip;
                rotated = r;

                break 'outer;
            }

            v2 = (-v2.1, v2.0);
            v3 = (-v3.1, v3.0);
        }
    }

    let mut v2026 = sub(p2026, p1);

    if flipped {
        v2026 = (v2026.0, -v2026.1);
    }

    for _ in 0..rotated {
        v2026 = (-v2026.1, v2026.0);
    }

    format!("{},{}", N1.0 + v2026.0, N1.1 + v2026.1).into()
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
