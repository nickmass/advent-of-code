pub fn part_one(input: &str) -> u32 {
    let waypoints = parse(input);
    distance(waypoints)
}

pub fn part_two(input: &str) -> u32 {
    let mut waypoints = Vec::with_capacity(input.len());
    waypoints.extend(parse(input));
    waypoints.sort_unstable();

    distance(waypoints)
}

fn parse(input: &str) -> impl Iterator<Item = Waypoint> {
    input
        .trim()
        .bytes()
        .filter_map(|b| Waypoint::try_from(b).ok())
}

fn distance<I: IntoIterator<Item = Waypoint>>(waypoints: I) -> u32 {
    let mut distance = 0;
    let mut waypoint = Waypoint::red();

    for next in waypoints {
        distance += waypoint.distance(next);
        waypoint = next;
    }

    distance
}

#[derive(Copy, Clone, PartialEq, Eq)]
struct Waypoint(u32);

impl Waypoint {
    fn red() -> Self {
        Waypoint(0)
    }

    fn distance(self, Waypoint(other): Waypoint) -> u32 {
        let Waypoint(pos) = self;

        if other <= pos {
            (other + 6) - pos
        } else {
            other - pos
        }
    }
}

struct WaypointParseErr;

impl TryFrom<u8> for Waypoint {
    type Error = WaypointParseErr;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        let value = match value {
            b'r' => 0,
            b'o' => 1,
            b'y' => 2,
            b'g' => 3,
            b'b' => 4,
            b'v' => 5,
            _ => return Err(WaypointParseErr),
        };

        Ok(Waypoint(value))
    }
}

impl std::cmp::Ord for Waypoint {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let Waypoint(pos) = *self;
        let Waypoint(other) = *other;

        let pos = if pos == 0 { 6 } else { pos };
        let other = if other == 0 { 6 } else { other };

        pos.cmp(&other).reverse()
    }
}

impl std::cmp::PartialOrd for Waypoint {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

#[test]
fn test() {
    let test_cases = [
        ("obbvb", 16),
        ("roygbv", 11),
        ("vbgyor", 30),
        ("vvvvvv", 35),
    ];

    for (input, result) in test_cases {
        assert_eq!(result, part_one(input));
    }

    let test_cases = [
        ("rybryb", 32),
        ("vrvbvg", 33),
        ("groovyyoyo", 55),
        ("roygbvroygbvroygbv", 103),
    ];

    for (input, result) in test_cases {
        assert_eq!(result, part_two(input));
    }
}
