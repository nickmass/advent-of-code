use std::{
    collections::BinaryHeap,
    ops::{Add, Sub},
};

use crate::{HashMap, HashSet};

pub fn part_one(input: &str) -> u64 {
    let input = input.trim().split("\n\n\n");

    let mut recursive_ascii_rooms = Vec::new();
    let mut mundane_rooms = MundaneMap::new();

    for room in input {
        let mut parts = room.split("\n\n");
        let Some(name) = parts.next() else {
            continue;
        };
        let Some(recursive) = parts.next() else {
            continue;
        };
        let Some(mundane) = parts.next() else {
            continue;
        };

        let name = name.as_bytes()[6];
        let recursive = AsciiGrid::new(recursive.trim());
        let mundane = AsciiGrid::new(mundane.trim());
        let mundane = MundaneGrid::new(&mundane);

        recursive_ascii_rooms.push((name, recursive));
        mundane_rooms.insert(name, mundane);
    }

    let mut recursive_rooms = RecursiveMap::with_capacity(recursive_ascii_rooms.len());

    for (name, grid) in &recursive_ascii_rooms {
        let recursive = RecursiveGrid::new(grid, &mundane_rooms);
        recursive_rooms.insert(*name, recursive);
    }

    let mut prev = recursive_rooms;
    let mut next = RecursiveMap::with_capacity(recursive_ascii_rooms.len());

    for _ in 0..8 {
        for (name, grid) in &recursive_ascii_rooms {
            let room = RecursiveGrid::new(grid, &prev);
            next.insert(*name, room);
        }
        std::mem::swap(&mut prev, &mut next);
        next.clear()
    }

    // Minus 1 distance because we do not actually leave the last grid section
    prev.get_costs(b'T').unwrap()[Connections::LeftRight as usize].unwrap() - 1
}

pub fn part_two(_input: &str) -> &'static str {
    "I did it!!!!"
}

struct AsciiGrid<'a> {
    cells: &'a [u8],
    width: usize,
    stride: usize,
    height: usize,
}

impl<'a> AsciiGrid<'a> {
    fn new(map: &'a str) -> Self {
        let mut height = 0;
        let mut width = 0;
        let cells = map.trim().as_bytes();

        for (idx, &b) in cells.iter().enumerate() {
            if b == b'\n' {
                if width == 0 {
                    width = idx;
                }
                height += 1;
            }
        }

        height += 1;

        Self {
            cells,
            width,
            stride: width + 1,
            height,
        }
    }

    fn idx(&self, Point(x, y): Point) -> Option<usize> {
        if x < 0 || y < 0 {
            return None;
        }

        let x = x as usize;
        let y = y as usize;

        if x >= self.width || y >= self.height {
            return None;
        }

        let idx = self.stride * y + x;

        Some(idx)
    }

    fn get(&self, p: Point) -> Option<u8> {
        let idx = self.idx(p)?;
        self.cells.get(idx).copied()
    }

    fn neighbors(&self, p: Point) -> impl Iterator<Item = (u8, Point)> {
        Point::directions()
            .into_iter()
            .flat_map(move |d| self.get(d + p).map(|c| (c, d + p)))
    }
}

struct MundaneGrid {
    connections: [Option<u64>; Connections::NUM],
    any_connections: bool,
}

impl MundaneGrid {
    fn new(grid: &AsciiGrid<'_>) -> Self {
        let mut connections = [None; Connections::NUM];

        let mut visited = HashSet::new();
        let mut search = BinaryHeap::new();
        let mut any_connections = false;

        // Fortunately both to tests and the input only have entrance on the centers of each edge
        let mid_x = grid.height as i64 / 2;
        let mid_y = grid.width as i64 / 2;
        let end_x = grid.height as i64 - 1;
        let end_y = grid.width as i64 - 1;

        let entrances = [
            Point(mid_x, 0),
            Point(0, mid_y),
            Point(end_x, mid_y),
            Point(mid_x, end_y),
        ];

        for c in Connections::all() {
            let (start_edge, end_edge) = c.edges();

            let start = entrances[start_edge as usize];
            let end = entrances[end_edge as usize];

            visited.clear();
            search.clear();
            search.push(PointSearch(0, start));

            let mut distance = None;
            while let Some(PointSearch(steps, p)) = search.pop() {
                if !visited.insert(p) {
                    continue;
                }

                if p == end {
                    // Plus 1 for the step out onto the next tile
                    distance = Some(steps + 1);
                    break;
                }

                let steps = steps + 1;
                for (cell, p) in grid.neighbors(p) {
                    if cell != b'.' {
                        continue;
                    }

                    search.push(PointSearch(steps, p));
                }
            }

            any_connections |= distance.is_some();
            connections[c as usize] = distance;
        }

        Self {
            connections,
            any_connections,
        }
    }
}

struct RecursiveGrid {
    connections: [Option<u64>; Connections::NUM],
    any_connections: bool,
}

impl RecursiveGrid {
    fn new<T: CostLookup>(grid: &AsciiGrid<'_>, mappings: &'_ T) -> Self {
        let mut connections = [None; Connections::NUM];

        // Fortunately both to tests and the input only have entrance on the centers of each edge
        let mid_x = grid.height as i64 / 2;
        let mid_y = grid.width as i64 / 2;
        let end_x = grid.height as i64 - 1;
        let end_y = grid.width as i64 - 1;

        let entrances = [
            Point(mid_x, 0),
            Point(0, mid_y),
            Point(end_x, mid_y),
            Point(mid_x, end_y),
        ];

        let mut search = BinaryHeap::new();
        let mut any_connections = false;

        for c in Connections::all() {
            let (start_edge, end_edge) = c.edges();

            let start = entrances[start_edge as usize];
            let end = entrances[end_edge as usize];

            search.clear();
            search.push(EdgePointSearch(0, start, start_edge));

            let mut distance = None;
            while let Some(EdgePointSearch(steps, p, enter_edge)) = search.pop() {
                let Some(cell) = grid.get(p) else {
                    continue;
                };

                let Some(map_conns) = mappings.get_costs(cell) else {
                    continue;
                };

                if p == end {
                    let Some(connection) = Connections::from_edges(enter_edge, end_edge) else {
                        continue;
                    };

                    let Some(cost) = map_conns[connection as usize] else {
                        continue;
                    };

                    distance = Some(steps + cost);
                    break;
                }

                for exit_edge in Edge::all() {
                    let Some(connection) = Connections::from_edges(enter_edge, exit_edge) else {
                        continue;
                    };

                    let dir = exit_edge.exit_direction();

                    let Some(cost) = map_conns[connection as usize] else {
                        continue;
                    };

                    search.push(EdgePointSearch(steps + cost, p + dir, exit_edge.transit()));
                }
            }

            any_connections |= distance.is_some();
            connections[c as usize] = distance;
        }

        Self {
            connections,
            any_connections,
        }
    }
}

#[repr(u8)]
#[derive(Debug, Copy, Clone)]
enum Connections {
    LeftRight,
    UpDown,
    LeftUp,
    LeftDown,
    RightUp,
    RightDown,
}

impl Connections {
    const NUM: usize = 6;

    fn all() -> [Self; Self::NUM] {
        [
            Self::LeftRight,
            Self::UpDown,
            Self::LeftUp,
            Self::LeftDown,
            Self::RightUp,
            Self::RightDown,
        ]
    }

    fn edges(&self) -> (Edge, Edge) {
        match self {
            Connections::LeftRight => (Edge::Left, Edge::Right),
            Connections::UpDown => (Edge::Top, Edge::Bottom),
            Connections::LeftUp => (Edge::Left, Edge::Top),
            Connections::LeftDown => (Edge::Left, Edge::Bottom),
            Connections::RightUp => (Edge::Right, Edge::Top),
            Connections::RightDown => (Edge::Right, Edge::Bottom),
        }
    }

    fn from_edges(a: Edge, b: Edge) -> Option<Self> {
        let conn = match (a, b) {
            (Edge::Left, Edge::Right) | (Edge::Right, Edge::Left) => Connections::LeftRight,
            (Edge::Top, Edge::Bottom) | (Edge::Bottom, Edge::Top) => Connections::UpDown,
            (Edge::Left, Edge::Top) | (Edge::Top, Edge::Left) => Connections::LeftUp,
            (Edge::Left, Edge::Bottom) | (Edge::Bottom, Edge::Left) => Connections::LeftDown,
            (Edge::Right, Edge::Top) | (Edge::Top, Edge::Right) => Connections::RightUp,
            (Edge::Right, Edge::Bottom) | (Edge::Bottom, Edge::Right) => Connections::RightDown,
            _ => return None,
        };

        Some(conn)
    }
}

#[repr(u8)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum Edge {
    Top,
    Left,
    Right,
    Bottom,
}

impl Edge {
    const NUM: usize = 4;

    fn all() -> [Self; Edge::NUM] {
        [Edge::Top, Edge::Left, Edge::Right, Edge::Bottom]
    }

    fn transit(&self) -> Edge {
        match self {
            Edge::Top => Edge::Bottom,
            Edge::Left => Edge::Right,
            Edge::Right => Edge::Left,
            Edge::Bottom => Edge::Top,
        }
    }

    fn exit_direction(&self) -> Point {
        match self {
            Edge::Top => Point::UP,
            Edge::Left => Point::LEFT,
            Edge::Right => Point::RIGHT,
            Edge::Bottom => Point::DOWN,
        }
    }
}

trait CostLookup {
    fn get_costs(&self, key: u8) -> Option<[Option<u64>; Connections::NUM]>;
}

struct MundaneMap {
    rooms: HashMap<u8, MundaneGrid>,
}

impl MundaneMap {
    fn new() -> Self {
        Self {
            rooms: HashMap::new(),
        }
    }

    fn insert(&mut self, key: u8, grid: MundaneGrid) {
        self.rooms.insert(key, grid);
    }
}

impl<'a> CostLookup for MundaneMap {
    fn get_costs(&self, key: u8) -> Option<[Option<u64>; Connections::NUM]> {
        let room = self.rooms.get(&key)?;
        if !room.any_connections {
            return None;
        }

        Some(room.connections)
    }
}

struct RecursiveMap {
    rooms: HashMap<u8, RecursiveGrid>,
}

impl RecursiveMap {
    fn with_capacity(capacity: usize) -> Self {
        Self {
            rooms: HashMap::with_capacity(capacity),
        }
    }

    fn insert(&mut self, key: u8, grid: RecursiveGrid) {
        self.rooms.insert(key, grid);
    }

    fn clear(&mut self) {
        self.rooms.clear();
    }
}

impl CostLookup for RecursiveMap {
    fn get_costs(&self, key: u8) -> Option<[Option<u64>; Connections::NUM]> {
        let room = self.rooms.get(&key)?;
        if !room.any_connections {
            return None;
        }

        Some(room.connections)
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
struct PointSearch(u64, Point);

impl Ord for PointSearch {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.0.cmp(&other.0).reverse()
    }
}

impl PartialOrd for PointSearch {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
struct EdgePointSearch(u64, Point, Edge);

impl Ord for EdgePointSearch {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.0.cmp(&other.0).reverse()
    }
}

impl PartialOrd for EdgePointSearch {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
struct Point(i64, i64);

impl Point {
    const LEFT: Point = Point(-1, 0);
    const RIGHT: Point = Point(1, 0);
    const UP: Point = Point(0, -1);
    const DOWN: Point = Point(0, 1);

    fn directions() -> [Self; 4] {
        [Self::LEFT, Self::RIGHT, Self::UP, Self::DOWN]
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
    let input = r#"Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##"#;

    assert_eq!(19472200, part_one(input));
}
