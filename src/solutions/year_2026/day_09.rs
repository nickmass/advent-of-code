use std::ops::{Add, BitAnd, BitOr, Sub};

pub fn part_one(input: &str) -> u64 {
    let mut grid = Grid::new(input);
    grid.basic_solve();
    grid.total_cost()
}

pub fn part_two(input: &str) -> u64 {
    let mut grid = Grid::new(input);
    grid.basic_solve();
    grid.complete_solve();
    grid.total_cost()
}

#[derive(Clone)]
struct Grid {
    cells: Vec<Cell>,
    width: usize,
    height: usize,
    traces: usize,
}

impl Grid {
    fn new(input: &str) -> Self {
        let mut width = 0;
        let mut height = 1;
        let mut traces = 0;

        let input = input.trim().as_bytes();
        let mut cells = Vec::new();

        for (idx, &b) in input.iter().enumerate() {
            match b {
                b'\n' => {
                    if width == 0 {
                        width = idx;
                    }
                    height += 1;
                }
                b => {
                    let c = Cell::try_from(b).unwrap();
                    if c != Cell::Obstruction {
                        traces += 1;
                    }
                    cells.push(c);
                }
            }
        }

        Self {
            cells,
            width,
            height,
            traces,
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

        Some(self.width * y + x)
    }

    fn get(&self, p: Point) -> Option<Cell> {
        let idx = self.idx(p)?;
        self.cells.get(idx).copied()
    }

    fn set(&mut self, p: Point, c: Cell) {
        let Some(slot) = self.idx(p).and_then(|idx| self.cells.get_mut(idx)) else {
            return;
        };

        *slot = c;
    }

    fn cost(&self, p: Point, c: Cell) -> u64 {
        let Some(_idx) = self.idx(p) else {
            return 0;
        };

        let base = c.cost();
        base * (1 + (p.0 as u64 * 1000) + (p.1 as u64))
    }

    fn neighbors(&self, p: Point) -> impl Iterator<Item = Point> + 'static {
        let offsets = [Point(-1, 0), Point(1, 0), Point(0, -1), Point(0, 1)];

        offsets.into_iter().map(move |o| p + o)
    }

    fn iter(&self) -> impl Iterator<Item = Point> + 'static {
        let width = self.width;
        let height = self.height;
        (0..height).flat_map(move |y| (0..width).map(move |x| Point(x as isize, y as isize)))
    }

    fn basic_solve(&mut self) {
        let mut changes = Vec::new();

        for point in self.iter() {
            if Some(Cell::Damaged) == self.get(point) {
                changes.push(point);
            }
        }

        while let Some(changed) = changes.pop() {
            let Some(cell) = self.find_connections(changed).cell() else {
                continue;
            };
            self.set(changed, cell);
            for point in self.neighbors(changed) {
                if Some(Cell::Damaged) != self.get(point) {
                    continue;
                }
                changes.push(point);
            }
        }
    }

    fn find_connections(&self, point: Point) -> Connections {
        if Some(Cell::Damaged) != self.get(point) {
            return Connections::NONE;
        }

        let mut connections = Connections::NONE;
        for neighbor in self.neighbors(point) {
            let Some(cell) = self.get(neighbor) else {
                continue;
            };

            let relative = point - neighbor;

            if cell.connects(relative) {
                connections.add_forced(neighbor - point);
            }

            if cell == Cell::Damaged {
                connections.add_potential(neighbor - point);
            }
        }

        connections
    }

    fn complete_solve(&mut self) {
        let damaged_count = self
            .iter()
            .flat_map(|p| self.get(p))
            .filter(|c| *c == Cell::Damaged)
            .count();

        let mut changes = Vec::new();
        let mut guesses = Vec::new();
        let mut tracker = Vec::new();

        let Some(guess) = self.find_guess_candidate() else {
            return;
        };

        let connections = self.find_connections(guess);
        for cell in connections.possibilities() {
            guesses.push((guess, cell, changes.len()));
        }

        'guess: while let Some((point, cell, change_len)) = guesses.pop() {
            while changes.len() > change_len {
                let p = changes.pop().unwrap();
                self.set(p, Cell::Damaged);
            }

            self.set(point, cell);
            changes.push(point);
            if !self.valid_loop(point) {
                continue 'guess;
            }

            tracker.clear();
            for n in self.neighbors(point) {
                if Some(Cell::Damaged) != self.get(n) {
                    continue;
                }
                tracker.push(n);
            }

            while let Some(point) = tracker.pop() {
                let connections = self.find_connections(point);
                if connections.invalid() {
                    continue 'guess;
                }
                let Some(cell) = connections.cell() else {
                    continue;
                };
                self.set(point, cell);
                changes.push(point);
                if connections.closes_loop() {
                    if !self.valid_loop(point) {
                        continue 'guess;
                    }
                }
                for n in self.neighbors(point) {
                    if Some(Cell::Damaged) != self.get(n) {
                        continue;
                    }
                    tracker.push(n);
                }
            }

            if changes.len() == damaged_count {
                return;
            }

            let Some(guess) = self.find_guess_candidate() else {
                continue 'guess;
            };

            let connections = self.find_connections(guess);
            for cell in connections.possibilities() {
                guesses.push((guess, cell, changes.len()));
            }
        }
    }

    fn find_guess_candidate(&self) -> Option<Point> {
        for p in self.iter() {
            let Some(Cell::Damaged) = self.get(p) else {
                continue;
            };

            let mut damaged = 0;
            for n in self.neighbors(p) {
                let Some(Cell::Damaged) = self.get(n) else {
                    continue;
                };
                damaged += 1;
            }

            if damaged <= 2 {
                return Some(p);
            }
        }

        None
    }

    fn valid_loop(&self, start: Point) -> bool {
        let mut count = 0;
        let mut current = start;
        let mut prev = None;
        while count < self.traces {
            let Some(cell) = self.get(current) else {
                return false;
            };
            let Some((a, b)) = cell.adjacent() else {
                return cell == Cell::Damaged;
            };

            let a = current + a;
            let b = current + b;

            if let Some(prev_p) = prev {
                if prev_p == a {
                    prev = Some(current);
                    current = b;
                } else {
                    prev = Some(current);
                    current = a;
                }
            } else if prev.is_none() {
                prev = Some(current);
                current = b;
            }

            count += 1;

            if current == start {
                break;
            }
        }

        count == self.traces
    }

    fn total_cost(&self) -> u64 {
        let mut total_cost = 0;
        for p in self.iter() {
            let Some(c) = self.get(p) else {
                continue;
            };

            total_cost += self.cost(p, c);
        }

        total_cost
    }

    #[allow(dead_code)]
    fn print(&self) {
        let mut row = 0;
        for p in self.iter() {
            if row != p.1 {
                println!();
                row = p.1;
            }

            let Some(cell) = self.get(p) else {
                continue;
            };

            let cell = char::from(cell);
            print!("{cell}");
        }
        println!();
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum Cell {
    Obstruction,
    Damaged,
    UpDown,
    LeftRight,
    DownRight,
    DownLeft,
    UpRight,
    UpLeft,
}

impl Cell {
    fn connects(&self, p: Point) -> bool {
        let Some((a, b)) = self.adjacent() else {
            return false;
        };

        a == p || b == p
    }

    fn cost(&self) -> u64 {
        match self {
            Cell::UpDown => 2,
            Cell::LeftRight => 3,
            Cell::DownRight => 5,
            Cell::DownLeft => 7,
            Cell::UpRight => 11,
            Cell::UpLeft => 13,
            _ => 0,
        }
    }

    fn all_connectors() -> &'static [Cell; 6] {
        &[
            Cell::UpDown,
            Cell::LeftRight,
            Cell::DownRight,
            Cell::DownLeft,
            Cell::UpRight,
            Cell::UpLeft,
        ]
    }

    fn adjacent(&self) -> Option<(Point, Point)> {
        let p = match self {
            Cell::UpDown => (Point::UP, Point::DOWN),
            Cell::LeftRight => (Point::LEFT, Point::RIGHT),
            Cell::DownRight => (Point::DOWN, Point::RIGHT),
            Cell::DownLeft => (Point::DOWN, Point::LEFT),
            Cell::UpRight => (Point::UP, Point::RIGHT),
            Cell::UpLeft => (Point::UP, Point::LEFT),
            _ => return None,
        };

        Some(p)
    }

    fn connections(&self) -> Connections {
        match self {
            Cell::Obstruction => Connections(0),
            Cell::Damaged => Connections(0xf0),
            Cell::UpDown => Connections::UP | Connections::DOWN,
            Cell::LeftRight => Connections::LEFT | Connections::RIGHT,
            Cell::DownRight => Connections::DOWN | Connections::RIGHT,
            Cell::DownLeft => Connections::DOWN | Connections::LEFT,
            Cell::UpRight => Connections::UP | Connections::RIGHT,
            Cell::UpLeft => Connections::UP | Connections::LEFT,
        }
    }
}

#[derive(Debug, Copy, Clone)]
struct CellParseErr;

impl TryFrom<u8> for Cell {
    type Error = CellParseErr;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        let c = match value {
            b'#' => Cell::Obstruction,
            b'.' => Cell::Damaged,
            b'|' => Cell::UpDown,
            b'-' => Cell::LeftRight,
            b'F' => Cell::DownRight,
            b'7' => Cell::DownLeft,
            b'L' => Cell::UpRight,
            b'J' => Cell::UpLeft,
            _ => return Err(CellParseErr),
        };

        Ok(c)
    }
}

impl From<Cell> for char {
    fn from(value: Cell) -> Self {
        match value {
            Cell::Obstruction => '#',
            Cell::Damaged => '.',
            Cell::UpDown => '|',
            Cell::LeftRight => '-',
            Cell::DownRight => 'F',
            Cell::DownLeft => '7',
            Cell::UpRight => 'L',
            Cell::UpLeft => 'J',
        }
    }
}

#[derive(Copy, Clone, PartialEq, Eq)]
struct Connections(u8);

impl Connections {
    const UP: Self = Connections(0x01);
    const DOWN: Self = Connections(0x02);
    const LEFT: Self = Connections(0x04);
    const RIGHT: Self = Connections(0x08);
    const NONE: Self = Connections(0x00);

    fn add_forced(&mut self, rel_point: Point) {
        let b = match rel_point {
            Point(0, -1) => Connections::UP,
            Point(0, 1) => Connections::DOWN,
            Point(-1, 0) => Connections::LEFT,
            Point(1, 0) => Connections::RIGHT,
            _ => Connections::NONE,
        };

        self.0 |= b.0 | b.0 << 4;
    }

    fn add_potential(&mut self, rel_point: Point) {
        let b = match rel_point {
            Point(0, -1) => Connections::UP,
            Point(0, 1) => Connections::DOWN,
            Point(-1, 0) => Connections::LEFT,
            Point(1, 0) => Connections::RIGHT,
            _ => Connections::NONE,
        };

        self.0 |= b.0 << 4;
    }

    fn cell(&self) -> Option<Cell> {
        let forced = self.0 & 0xf;
        let potential = self.0 >> 4;

        let mut found_potential = None;

        for cell in Cell::all_connectors() {
            let Connections(conn) = cell.connections();
            if conn == forced {
                return Some(*cell);
            }
            if conn == potential {
                found_potential = Some(*cell);
            }
        }

        found_potential
    }

    fn possibilities(&self) -> impl Iterator<Item = Cell> {
        let forced = self.0 & 0xf;
        let potential = self.0 >> 4;
        let any_conn = forced | potential;

        Cell::all_connectors().iter().filter_map(move |c| {
            let Connections(conn) = c.connections();
            if any_conn & conn == conn && forced & conn == forced {
                Some(*c)
            } else {
                None
            }
        })
    }

    fn invalid(&self) -> bool {
        (self.0 & 0xf).count_ones() > 2
    }

    fn closes_loop(&self) -> bool {
        (self.0 & 0xf).count_ones() == 2
    }
}

impl BitOr for Connections {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        Connections(self.0 | rhs.0)
    }
}

impl BitAnd for Connections {
    type Output = Self;

    fn bitand(self, rhs: Self) -> Self::Output {
        Connections(self.0 & rhs.0)
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
struct Point(isize, isize);

impl Point {
    const UP: Point = Point(0, -1);
    const DOWN: Point = Point(0, 1);
    const LEFT: Point = Point(-1, 0);
    const RIGHT: Point = Point(1, 0);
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
    let input = r#"...#..
......
F...F.
L..7..
......
...#.."#;

    assert_eq!(290521, part_one(input));
    assert_eq!(662985, part_two(input));
}
