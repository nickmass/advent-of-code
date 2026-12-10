use std::{
    cmp::{Ord, Ordering, PartialOrd},
    collections::BinaryHeap,
    ops::{Add, Sub},
};

use crate::{HashMap, HashSet};

pub fn part_one(input: &str) -> u64 {
    let regions = input.trim().split("\n\n");

    let mut result = 1;
    for region in regions {
        let solver = Solver::new(region);
        result *= solver.solve_part_one().unwrap();
    }

    result
}

pub fn part_two(input: &str) -> u64 {
    let regions = input.trim().split("\n\n");

    let mut result = 1;
    for region in regions {
        let solver = Solver::new(region);
        result *= solver.solve_part_two().unwrap();
    }

    result
}

struct Solver {
    robots: Vec<Point>,
    map: DistanceGrid,
}

impl Solver {
    fn new(region: &str) -> Self {
        let (grid, robots, shelters) = Grid::new(region);
        let mut map = DistanceGrid::new(grid.width, grid.height);

        let mut visited = HashSet::new();
        let mut search_stack = Vec::new();
        for &shelter in &shelters {
            visited.clear();
            search_stack.clear();
            search_stack.push((shelter, 0));

            while let Some((point, dist)) = search_stack.pop() {
                if !visited.insert(point) {
                    continue;
                }

                map.set(point, dist);

                let dist = dist + 1;
                for n in grid.neighbors(point) {
                    if visited.contains(&n) {
                        continue;
                    }

                    search_stack.push((n, dist));
                }
            }
        }

        Self { robots, map }
    }

    fn solve_part_one(&self) -> Option<u64> {
        let mut total = 0;
        for robot in self.robots.iter().copied() {
            let steps = self.map.get(robot)?;
            total += steps as u64;
        }

        Some(total)
    }

    fn solve_part_two(&self) -> Option<u64> {
        let mut robots = ArrayVec::<15, _>::new();
        let mut dist = 0;
        for &robot in self.robots.iter() {
            robots.push(robot);
            dist += self.map.get(robot).unwrap() as u32;
        }

        let mut step_score = HashMap::new();
        let mut search_stack = BinaryHeap::new();
        step_score.insert(robots.clone(), 0);
        search_stack.push(DistanceSearch::new(robots, dist, 0));

        while let Some(DistanceSearch { robots, steps, .. }) = search_stack.pop() {
            if let Some(best) = step_score.get(&robots)
                && *best < steps
            {
                continue;
            }

            let steps = steps + 1;

            for dir in Point::directions() {
                let mut made_move = false;
                let mut max_dist = 0;
                let mut robots = robots.clone();
                for robot in robots.iter_mut() {
                    let new_p = *robot + dir;
                    let dist = match self.map.get(new_p) {
                        None => self.map.get(*robot).unwrap() as u32,
                        Some(n) => {
                            made_move = true;
                            *robot = new_p;
                            n as u32
                        }
                    };
                    max_dist = max_dist.max(dist);
                }

                if !made_move {
                    continue;
                }

                if max_dist == 0 {
                    return Some(steps as u64);
                }

                let mut new_best = true;
                step_score
                    .entry(robots.clone())
                    .and_modify(|e| {
                        if steps < *e {
                            *e = steps;
                        } else {
                            new_best = false;
                        }
                    })
                    .or_insert(steps);

                if new_best {
                    search_stack.push(DistanceSearch::new(robots, max_dist, steps));
                }
            }
        }

        None
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct DistanceSearch {
    robots: ArrayVec<15, Point>,
    steps: u32,
    cost: u32,
}

impl DistanceSearch {
    fn new(robots: ArrayVec<15, Point>, dist: u32, steps: u32) -> Self {
        let cost = steps + dist;

        Self {
            robots,
            steps,
            cost,
        }
    }
}

impl Ord for DistanceSearch {
    fn cmp(&self, other: &Self) -> Ordering {
        self.cost.cmp(&other.cost).reverse()
    }
}

impl PartialOrd for DistanceSearch {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

struct DistanceGrid {
    cells: Vec<u16>,
    width: u32,
    height: u32,
}

impl DistanceGrid {
    fn new(width: u32, height: u32) -> Self {
        let cells = vec![u16::MAX; (width * height) as usize];
        Self {
            cells,
            width,
            height,
        }
    }

    fn idx(&self, Point(x, y): Point) -> Option<usize> {
        if x < 0 || y < 0 {
            return None;
        }

        let x = x as u32;
        let y = y as u32;

        if x >= self.width || y >= self.height {
            return None;
        }

        Some((self.width * y + x) as usize)
    }

    fn get(&self, p: Point) -> Option<u16> {
        let idx = self.idx(p)?;
        self.cells.get(idx).copied().filter(|n| *n != u16::MAX)
    }

    fn set(&mut self, p: Point, v: u16) {
        let Some(idx) = self.idx(p) else {
            return;
        };
        let Some(cell) = self.cells.get_mut(idx) else {
            return;
        };

        *cell = v
    }
}

struct Grid {
    cells: Vec<bool>,
    width: u32,
    height: u32,
}

impl Grid {
    fn new(region: &str) -> (Self, Vec<Point>, Vec<Point>) {
        let region = region.trim().as_bytes();
        let mut width = 0;
        let mut height = 1;
        let mut x = 0;
        let mut y = 0;
        let mut robots = Vec::new();
        let mut shelters = Vec::new();
        let mut cells = Vec::with_capacity(region.len());

        for &b in region.iter() {
            if b == b'\n' {
                height += 1;
                if width == 0 {
                    width = x as u32;
                }
                x = 0;
                y += 1;
                continue;
            } else if b == b'@' {
                robots.push(Point(x, y));
            } else if b == b'S' {
                shelters.push(Point(x, y));
            }

            cells.push(b != b'#');
            x += 1;
        }

        (
            Self {
                cells,
                width,
                height,
            },
            robots,
            shelters,
        )
    }

    fn idx(&self, Point(x, y): Point) -> Option<usize> {
        if x < 0 || y < 0 {
            return None;
        }

        let x = x as u32;
        let y = y as u32;

        if x >= self.width || y >= self.height {
            return None;
        }

        Some((self.width * y + x) as usize)
    }

    fn get(&self, p: Point) -> Option<bool> {
        let idx = self.idx(p)?;
        self.cells.get(idx).copied()
    }

    fn neighbors(&self, p: Point) -> impl Iterator<Item = Point> {
        let offsets = Point::directions();

        offsets
            .into_iter()
            .map(move |o| p + o)
            .flat_map(|p| self.get(p).map(|c| (p, c)))
            .filter(|(_p, c)| *c)
            .map(|(p, _c)| p)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct ArrayVec<const N: usize, T> {
    items: [T; N],
    len: u8,
}

impl<const N: usize, T: Default + Copy + Clone> ArrayVec<N, T> {
    fn new() -> Self {
        let items = [T::default(); N];
        let len = 0;
        Self { items, len }
    }

    fn len(&self) -> usize {
        self.len as usize
    }

    fn push(&mut self, item: T) {
        if self.len() < N {
            self.items[self.len()] = item;
            self.len += 1;
        }
    }

    fn iter_mut(&mut self) -> impl Iterator<Item = &mut T> {
        let len = self.len();
        self.items[0..len].iter_mut()
    }
}

#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash)]
struct Point(i8, i8);

impl Point {
    fn directions() -> [Point; 4] {
        [Point(-1, 0), Point(1, 0), Point(0, -1), Point(0, 1)]
    }
}

impl Add for Point {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Point(self.0 + rhs.0, self.1 + rhs.1)
    }
}

impl Sub for Point {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Point(self.0 - rhs.0, self.1 - rhs.1)
    }
}

#[test]
fn test() {
    let input = r#"###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################"#;

    assert_eq!(48384, part_one(input));
    assert_eq!(11424, part_two(input));
}
