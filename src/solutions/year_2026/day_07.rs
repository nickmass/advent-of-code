use std::ops::{Add, Div, Index, IndexMut, Mul, Neg, Range, Sub};

use crate::{HashMap, HashSet};

pub fn part_one(input: &str) -> Coord<i64> {
    let mut input: Vec<_> = input
        .trim()
        .lines()
        .map(|l| Location::new(l).unwrap())
        .collect();
    input.sort_unstable_by_key(|l| l.name);

    let mut locations = Vec::new();
    let mut mapping = HashMap::new();
    let mut prev = None;

    for location in input {
        match prev {
            None => prev = Some((location.name, locations.len())),
            Some((name, start_idx)) if name != location.name => {
                mapping.insert(name, start_idx..locations.len());
                prev = Some((location.name, locations.len()));
            }
            _ => (),
        }

        locations.push(location);
    }

    if let Some((prev, start_idx)) = prev {
        mapping.insert(prev, start_idx..locations.len());
    }

    resolve_location("SHOVEL", &locations, &mapping).unwrap()
}

pub fn part_two(input: &str) -> Coord<Frac> {
    let locations: Vec<_> = input
        .trim()
        .lines()
        .map(|l| Location::new(l).unwrap())
        .collect();
    let mut solver = Solver::new();

    let mut visited = HashSet::new();
    search_deps("X", &locations, &mut visited, &mut solver, true);
    visited.clear();
    search_deps("X", &locations, &mut visited, &mut solver, false);

    solver.solve();

    solver.resolve("X").unwrap()
}

fn resolve_location<'a>(
    target: &str,
    locations: &[Location<'a>],
    mapping: &HashMap<&'a str, Range<usize>>,
) -> Option<Coord<i64>> {
    let range = mapping.get(target)?;
    for location in locations.get(range.clone())? {
        let coord = match location.position {
            Position::Absolute(coord) => coord,
            Position::Relative(name, relative) => {
                let Some(coord) = resolve_location(name, locations, mapping) else {
                    continue;
                };
                relative + coord
            }
            Position::Between(left, right) => {
                let Some(left_coord) = resolve_location(left, locations, mapping) else {
                    continue;
                };
                let Some(right_coord) = resolve_location(right, locations, mapping) else {
                    continue;
                };
                left_coord.between(right_coord)
            }
        };

        return Some(coord);
    }

    None
}

fn search_deps<'a>(
    target: &'a str,
    locations: &[Location<'a>],
    visited: &mut HashSet<usize>,
    solver: &mut Solver<'a>,
    first_pass: bool,
) {
    for (idx, location) in locations.iter().enumerate() {
        if !location.has_dep(target) {
            continue;
        }

        if !visited.insert(idx) {
            continue;
        }

        if first_pass {
            solver.declare_row(location);
        } else {
            solver.add_row(location);
        }

        search_deps(location.name, locations, visited, solver, first_pass);
        match location.position {
            Position::Absolute(_) => (),
            Position::Relative(name, _relative) => {
                search_deps(name, locations, visited, solver, first_pass);
            }
            Position::Between(left, right) => {
                search_deps(left, locations, visited, solver, first_pass);
                search_deps(right, locations, visited, solver, first_pass);
            }
        };
    }
}

struct Solver<'a> {
    vars: Vec<&'a str>,
    solution: Vec<Option<Coord<Frac>>>,
    var_mapping: HashMap<&'a str, Variable>,
    rows: Vec<SolverRow>,
}

impl<'a> Solver<'a> {
    fn new() -> Self {
        Self {
            vars: Vec::new(),
            solution: Vec::new(),
            var_mapping: HashMap::new(),
            rows: Vec::new(),
        }
    }

    fn var(&mut self, name: &'a str) -> Variable {
        if let Some(var) = self.var_mapping.get(name) {
            return *var;
        }

        let var = Variable(self.vars.len());
        self.vars.push(name);
        self.solution.push(None);
        self.var_mapping.insert(name, var);

        var
    }

    fn declare_row(&mut self, location: &Location<'a>) {
        match location.position {
            Position::Absolute(_) => (),
            Position::Relative(name, _) => {
                let _ = self.var(name);
            }
            Position::Between(left, right) => {
                let _ = self.var(left);
                let _ = self.var(right);
            }
        }
        let _ = self.var(location.name);
    }

    fn add_row(&mut self, location: &Location<'a>) {
        let target = self.var(location.name);
        match location.position {
            Position::Absolute(coord) => {
                let mut row = self.create_row();
                row.set_var(target, 1);
                row.set_value(coord.to_frac());
                self.rows.push(row);
            }
            Position::Relative(name, coord) => {
                let rel = self.var(name);
                let mut row = self.create_row();
                row.set_var(target, 1);
                row.set_var(rel, -1);
                row.set_value(coord.to_frac());
                self.rows.push(row);
            }
            Position::Between(left, right) => {
                let left = self.var(left);
                let right = self.var(right);
                let mut row = self.create_row();
                row.set_var(target, 2);
                row.set_var(left, -1);
                row.set_var(right, -1);
                row.set_value(Coord(0.into(), 0.into()));
                self.rows.push(row);
            }
        }
    }

    fn create_row(&self) -> SolverRow {
        SolverRow::new(self.vars.len())
    }

    fn solve(&mut self) {
        let mut h = 0;
        let mut k = 0;

        let m = self.rows.len();
        let n = self.vars.len();

        while h < m && k < n {
            let mut max = (h, Frac::from(0));
            for i in h..m {
                let v = self.rows[i][k].abs();
                if v > max.1 {
                    max = (i, v);
                }
            }
            let i_max = max.0;
            let v_max = max.1;
            if v_max.is_zero() {
                k += 1;
            } else {
                self.rows.swap(h, i_max);

                for i in h + 1..m {
                    let a = self.rows[i][k];
                    let b = self.rows[h][k];
                    let f = a / b;
                    self.rows[i][k] = 0.into();
                    for j in k + 1..n {
                        let a = self.rows[i][j];
                        let b = self.rows[h][j];
                        self.rows[i][j] = a - b * f;
                    }
                    let v_a = self.rows[i].value;
                    let v_b = self.rows[h].value;
                    self.rows[i].value = v_a - v_b * f;
                }
                h += 1;
                k += 1;
            }
        }

        for row in self.rows.iter().rev() {
            let i = row.cols.iter().position(|v| !v.is_zero()).unwrap();
            let mut sum = row.value;
            for j in i + 1..n {
                if !row[j].is_zero() {
                    if let Some(var) = self.solution[j] {
                        sum = sum - (var * row[j]);
                    } else {
                        // I truly do not understand how this works while regularly hitting this `else` block
                    }
                }
            }
            self.solution[i] = Some(sum / row[i]);
        }
    }

    #[allow(dead_code)]
    fn print(&self) {
        for v in self.vars.iter() {
            print!("{v},");
        }
        println!("");

        for row in self.rows.iter() {
            row.print();
        }
    }

    fn resolve(&self, target: &'a str) -> Option<Coord<Frac>> {
        let Variable(idx) = self.var_mapping.get(target)?;
        self.solution.get(*idx).copied()?
    }
}

struct SolverRow {
    cols: Vec<Frac>,
    value: Coord<Frac>,
}

impl SolverRow {
    fn new(len: usize) -> Self {
        let cols = vec![Frac::from(0); len];
        Self {
            cols,
            value: Coord(0.into(), 0.into()),
        }
    }

    fn set_var(&mut self, Variable(var): Variable, factor: impl Into<Frac>) {
        self.cols[var] = factor.into();
    }

    fn set_value(&mut self, value: Coord<Frac>) {
        self.value = value;
    }

    fn print(&self) {
        for c in self.cols.iter() {
            print!("{c},");
        }
        println!("{}x{}", self.value.0, self.value.1);
    }
}

impl IndexMut<usize> for SolverRow {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        self.cols.index_mut(index)
    }
}

impl Index<usize> for SolverRow {
    type Output = Frac;

    fn index(&self, index: usize) -> &Self::Output {
        self.cols.index(index)
    }
}

#[derive(Copy, Clone, PartialEq, Eq)]
struct Variable(usize);

#[derive(Debug, Copy, Clone)]
enum Position<'a> {
    Absolute(Coord<i64>),
    Relative(&'a str, Coord<i64>),
    Between(&'a str, &'a str),
}

struct Location<'a> {
    name: &'a str,
    position: Position<'a>,
}

impl<'a> Location<'a> {
    fn new(line: &'a str) -> Option<Self> {
        let (name, rest) = line.split_once(" is ")?;
        let position = if rest.starts_with("at ") {
            let rest = rest.trim_start_matches("at ");
            let (x, y) = rest.split_once(',')?;
            let x = x.parse().ok()?;
            let y = y.parse().ok()?;
            Position::Absolute(Coord(x, y))
        } else if rest.starts_with("between ") {
            let rest = rest.trim_start_matches("between ");
            let (left, right) = rest.split_once(" and ")?;
            Position::Between(left, right)
        } else {
            let (coords, name) = rest.split_once(" from ")?;
            let (x, y) = coords.split_once(',')?;
            let x = x.parse().ok()?;
            let y = y.parse().ok()?;
            Position::Relative(name, Coord(x, y))
        };

        Some(Location { name, position })
    }

    fn has_dep(&self, target: &str) -> bool {
        self.name == target
            || match self.position {
                Position::Absolute(_) => false,
                Position::Relative(n, _) => n == target,
                Position::Between(l, r) => l == target || r == target,
            }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct Coord<T>(T, T);

impl Coord<i64> {
    fn between(&self, other: Self) -> Self {
        let c = *self + other;

        Coord(c.0 / 2, c.1 / 2)
    }

    fn to_frac(&self) -> Coord<Frac> {
        Coord(self.0.into(), self.1.into())
    }
}

impl<T: std::fmt::Display> std::fmt::Display for Coord<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{}", self.0, self.1)
    }
}

impl<T: Add<Output = T>> Add for Coord<T> {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Coord(self.0 + rhs.0, self.1 + rhs.1)
    }
}

impl<T: Neg<Output = T>> Neg for Coord<T> {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Coord(-self.0, -self.1)
    }
}

impl<T: Sub<Output = T>> Sub for Coord<T> {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Coord(self.0 - rhs.0, self.1 - rhs.1)
    }
}

impl<T: Mul<Output = T> + Copy> Mul<T> for Coord<T> {
    type Output = Self;

    fn mul(self, rhs: T) -> Self::Output {
        Coord(self.0 * rhs, self.1 * rhs)
    }
}

impl<T: Div<Output = T> + Copy> Div<T> for Coord<T> {
    type Output = Self;

    fn div(self, rhs: T) -> Self::Output {
        Coord(self.0 / rhs, self.1 / rhs)
    }
}

#[derive(Debug, Copy, Clone)]
pub struct Frac(i64, i64);

impl From<i64> for Frac {
    fn from(value: i64) -> Self {
        Frac(value.into(), 1)
    }
}

impl Frac {
    fn abs(&self) -> Self {
        Frac(self.0.abs(), self.1.abs())
    }

    fn is_zero(&self) -> bool {
        self.0 == 0
    }

    fn simplify(&self) -> Self {
        let me = if self.0.is_negative() && self.1.is_negative() {
            Frac(self.0.abs(), self.1.abs())
        } else {
            *self
        };

        if me.0 % me.1 == 0 {
            Frac(me.0 / me.1, 1)
        } else {
            let gcd = gcd(me.0, me.1);

            Frac(me.0 / gcd, me.1 / gcd)
        }
    }
}

impl std::fmt::Display for Frac {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = self.simplify();
        if s.1 == 1 {
            write!(f, "{}", s.0)
        } else {
            write!(f, "{}/{}", s.0, s.1)
        }
    }
}

impl Add for Frac {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        if self.1 != rhs.1 {
            let det = self.1 * rhs.1;
            Frac((self.0 * rhs.1) + (rhs.0 * self.1), det).simplify()
        } else {
            Frac(self.0 + rhs.0, self.1).simplify()
        }
    }
}

impl Neg for Frac {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Frac(-self.0, self.1).simplify()
    }
}

impl Sub for Frac {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        (self + (-rhs)).simplify()
    }
}

impl Mul for Frac {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        Frac(self.0 * rhs.0, self.1 * rhs.1).simplify()
    }
}

impl Div for Frac {
    type Output = Self;

    fn div(self, rhs: Self) -> Self::Output {
        Frac(self.0 * rhs.1, self.1 * rhs.0).simplify()
    }
}

impl std::cmp::PartialOrd for Frac {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let (me, other) = if self.1 != other.1 {
            ((self.0 * other.1), (other.0 * self.1))
        } else {
            (self.0, other.0)
        };

        Some(me.cmp(&other))
    }
}

impl std::cmp::PartialEq for Frac {
    fn eq(&self, other: &Self) -> bool {
        let (me, other) = if self.1 != other.1 {
            ((self.0 * other.1), (other.0 * self.1))
        } else {
            (self.0, other.0)
        };

        me == other
    }
}

fn gcd(a: i64, b: i64) -> i64 {
    let a = a.abs();
    let b = b.abs();
    let mut n = a.min(b);
    while n > 1 {
        if a % n == 0 && b % n == 0 {
            return n;
        }
        n -= 1;
    }

    1
}

#[test]
fn test() {
    let input = r#"A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B"#;

    assert_eq!(Coord(10185, 13797), part_one(input));
}
