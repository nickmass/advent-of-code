use crate::{HashMap, HashSet};

pub fn part_one(input: &str) -> u32 {
    let grid = Grid::new(input);
    grid.center()
}

pub fn part_two(input: &str) -> Coord {
    solve_part_two(input, [(47, 30), (29, 59), (56, 35)], 2026)
}

fn solve_part_two(input: &str, mapping: [(isize, isize); 3], target: u32) -> Coord {
    let grid = Grid::new(input);
    let edge_len = grid.edge_len as isize;

    let mut actual_coords = [(0, 0); 3];
    for (idx, coord) in actual_coords.iter_mut().enumerate() {
        *coord = grid.find(idx as u32 + 1).expect("mapping not found");
    }

    let target_coord = grid.find(target).expect("target not found");

    for view in all_views() {
        let mapped_coords = actual_coords.map(|(x, y)| view.coords(x, y, edge_len));
        let offset = (
            mapping[0].0 - mapped_coords[0].0,
            mapping[0].1 - mapped_coords[0].1,
        );

        if mapped_coords[1].0 + offset.0 == mapping[1].0
            && mapped_coords[1].1 + offset.1 == mapping[1].1
            && mapped_coords[2].0 + offset.0 == mapping[2].0
            && mapped_coords[2].1 + offset.1 == mapping[2].1
        {
            let target_coord = view.coords(target_coord.0, target_coord.1, edge_len);
            return Coord(target_coord.0 + offset.0, target_coord.1 + offset.1);
        }
    }

    panic!("no mapping found")
}

struct Line {
    id: u32,
    neighbors: ArrayVec<4, u32>,
}

impl Line {
    fn new(line: &str) -> Option<Line> {
        let (id, rest) = line.split_once('-')?;
        let id = id.parse().ok()?;
        let rest = rest.split(',').filter_map(|n| n.parse().ok());

        Some(Line {
            id,
            neighbors: rest.collect(),
        })
    }
}

struct Grid {
    cells: Vec<Option<u32>>,
    edge_len: usize,
}

impl Grid {
    fn new(input: &str) -> Self {
        let entries = input.trim().lines().filter_map(Line::new);
        let mut connections = HashMap::new();

        for line in entries {
            for neighbor in line.neighbors.iter() {
                let sub_entry = connections.entry(*neighbor).or_insert(ArrayVec::new());
                sub_entry.push(line.id);
            }
            let main_entry = connections.entry(line.id).or_insert(ArrayVec::new());
            main_entry.extend(line.neighbors.iter().copied());
        }

        let edge_len = connections.len().isqrt();
        let cells = vec![None; edge_len * edge_len];
        let mut grid = Self { cells, edge_len };

        grid.fill(&connections);
        grid
    }

    fn fill(&mut self, connections: &HashMap<u32, ArrayVec<4, u32>>) {
        let mut filled = HashSet::new();
        let mut top_left = None;
        for (id, n) in connections.iter() {
            if n.len() != 2 {
                continue;
            }

            top_left = Some(*id);
            break;
        }

        let top_left = top_left.expect("no corner found");
        self.set(top_left, 0, 0);
        filled.insert(top_left);

        let edge_len = self.edge_len as isize;
        // Top
        self.fill_edge(connections, &mut filled, 1..edge_len, 0..1, top_left);
        // Left
        self.fill_edge(connections, &mut filled, 0..1, 1..edge_len, top_left);

        for y in 1..edge_len {
            'outer: for x in 1..edge_len {
                let left = self.get(x - 1, y).unwrap();
                let top = self.get(x, y - 1).unwrap();
                for c0 in connections.get(&top).unwrap().iter() {
                    if filled.contains(c0) {
                        continue;
                    }
                    for c1 in connections.get(&left).unwrap().iter() {
                        if c0 == c1 {
                            self.set(*c0, x, y);
                            filled.insert(*c0);
                            continue 'outer;
                        }
                    }
                }
            }
        }
    }

    fn fill_edge(
        &mut self,
        connections: &HashMap<u32, ArrayVec<4, u32>>,
        filled: &mut HashSet<u32>,
        x_range: std::ops::Range<isize>,
        y_range: std::ops::Range<isize>,
        mut prev: u32,
    ) {
        for y in y_range {
            for x in x_range.clone() {
                let entry = connections.get(&prev).unwrap();
                for e in entry.iter() {
                    if filled.contains(e) {
                        continue;
                    }

                    if connections.get(e).unwrap().len() >= 4 {
                        continue;
                    }

                    prev = *e;
                    filled.insert(*e);
                    self.set(*e, x, y);
                    break;
                }
            }
        }
    }

    fn idx(&self, x: isize, y: isize) -> Option<usize> {
        if x < 0 || y < 0 {
            return None;
        }

        let x = x as usize;
        let y = y as usize;

        if x >= self.edge_len || y >= self.edge_len {
            return None;
        }

        Some(y * self.edge_len + x)
    }

    fn get(&self, x: isize, y: isize) -> Option<u32> {
        self.idx(x, y)
            .and_then(|idx| self.cells.get(idx))
            .cloned()?
    }

    fn set(&mut self, id: u32, x: isize, y: isize) {
        if let Some(c) = self.idx(x, y).and_then(|idx| self.cells.get_mut(idx)) {
            *c = Some(id);
        }
    }

    fn center(&self) -> u32 {
        let coord = self.edge_len as isize / 2;
        self.get(coord, coord).unwrap_or(0)
    }

    fn find(&self, target: u32) -> Option<(isize, isize)> {
        let edge_len = self.edge_len as isize;
        for y in 0..edge_len {
            for x in 0..edge_len {
                if let Some(c) = self.get(x, y)
                    && c == target
                {
                    return Some((x, y));
                }
            }
        }

        None
    }
}

struct ArrayVec<const N: usize, T> {
    items: [T; N],
    len: usize,
}

impl<const N: usize, T: Copy + Default> ArrayVec<N, T> {
    fn new() -> Self {
        let items = [T::default(); N];
        let len = 0;

        Self { items, len }
    }

    fn len(&self) -> usize {
        self.len
    }

    fn push(&mut self, item: T) {
        self.items[self.len] = item;
        self.len += 1;
    }

    fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) {
        for i in iter {
            self.push(i);
        }
    }

    fn iter(&self) -> impl Iterator<Item = &T> + '_ {
        (0..self.len).into_iter().map(|i| &self.items[i])
    }
}

impl<const N: usize, T: Copy + Default> FromIterator<T> for ArrayVec<N, T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let mut vec = ArrayVec::new();
        for i in iter {
            vec.push(i)
        }

        vec
    }
}

fn all_views() -> [Box<dyn GridIdx>; 8] {
    [
        Box::new(Identity),
        Box::new(Identity.rotate()),
        Box::new(Identity.rotate().rotate()),
        Box::new(Identity.rotate().rotate().rotate()),
        Box::new(Identity.flip()),
        Box::new(Identity.flip().rotate()),
        Box::new(Identity.flip().rotate().rotate()),
        Box::new(Identity.flip().rotate().rotate().rotate()),
    ]
}

trait GridIdx {
    fn coords(&self, x: isize, y: isize, edge_len: isize) -> (isize, isize);

    fn flip(self) -> VertFlip
    where
        Self: Sized + 'static,
    {
        VertFlip(Box::new(self))
    }

    fn rotate(self) -> Rotate
    where
        Self: Sized + 'static,
    {
        Rotate(Box::new(self))
    }
}

struct Identity;

impl GridIdx for Identity {
    fn coords(&self, x: isize, y: isize, _edge_len: isize) -> (isize, isize) {
        (x, y)
    }
}

struct VertFlip(Box<dyn GridIdx>);
impl GridIdx for VertFlip {
    fn coords(&self, x: isize, y: isize, edge_len: isize) -> (isize, isize) {
        let edge = edge_len - 1;
        let y = edge - y;
        self.0.coords(x, y, edge_len)
    }
}

struct Rotate(Box<dyn GridIdx>);
impl GridIdx for Rotate {
    fn coords(&self, x: isize, y: isize, edge_len: isize) -> (isize, isize) {
        let edge = edge_len - 1;
        let temp = edge - y;
        let y = x;
        let x = temp;
        self.0.coords(x, y, edge_len)
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct Coord(isize, isize);

impl std::fmt::Display for Coord {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{}", self.0, self.1)
    }
}

#[test]
fn test() {
    let input = r#"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3"#;

    assert_eq!(6, part_one(input));
    assert_eq!(
        Coord(12, 22),
        solve_part_two(input, [(11, 20), (10, 22), (12, 20)], 7)
    );
}
