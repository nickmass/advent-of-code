use std::ops::Range;

use crate::HashMap;

pub fn part_one(input: &str) -> Coord {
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

pub fn part_two(_input: &str) -> Coord {
    Coord(0, 0)
}

fn resolve_location<'a>(
    target: &str,
    locations: &[Location<'a>],
    mapping: &HashMap<&'a str, Range<usize>>,
) -> Option<Coord> {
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

#[derive(Debug, Copy, Clone)]
enum Position<'a> {
    Absolute(Coord),
    Relative(&'a str, Coord),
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
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct Coord(isize, isize);

impl Coord {
    fn between(&self, other: Coord) -> Coord {
        let c = *self + other;

        Coord(c.0 / 2, c.1 / 2)
    }
}

impl std::fmt::Display for Coord {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{}", self.0, self.1)
    }
}

impl std::ops::Add for Coord {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Coord(self.0 + rhs.0, self.1 + rhs.1)
    }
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
