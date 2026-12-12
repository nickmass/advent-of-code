use crate::HashSet;

use std::str::FromStr;

pub fn part_one(input: &str) -> i64 {
    let mut acc = 2026;

    for line in input.trim().lines().filter_map(|l| l.parse::<Line>().ok()) {
        if line.condition.test(acc) {
            acc = line.instruction.apply(acc);
        }
    }

    acc
}

pub fn part_two(input: &str) -> usize {
    // this is very memory intensive and the SPLIT point constant might be input dependent,
    // changing it by 1 or 2 in either direction could cause panics to prevent it from using
    // all system memory
    solve_part_two::<97>(input)
}

fn solve_part_two<const SPLIT: usize>(input: &str) -> usize {
    let mut ranges = vec![Range::new()];
    let mut next_ranges = Vec::new();

    let lines: Vec<_> = input
        .trim()
        .lines()
        .filter_map(|l| l.parse::<Line>().ok())
        .collect();

    let split_line = SPLIT;

    for (idx, line) in lines.iter().enumerate() {
        for r in ranges.drain(..) {
            let (t, f) = line.condition.split_range(r);

            if let Some(mut t) = t {
                t = line.instruction.apply_range(t);
                next_ranges.push(t);
            }
            if let Some(f) = f {
                next_ranges.push(f);
            }
        }

        if next_ranges.len() > 1024 * 1024 * 160 {
            panic!("forward search overflow");
        }

        std::mem::swap(&mut ranges, &mut next_ranges);

        if idx >= SPLIT {
            break;
        }
    }

    let mut options = HashSet::new();
    let mut next_options = HashSet::new();
    options.insert(2026);

    for (idx, line) in lines.iter().rev().enumerate() {
        let idx = lines.len() - (idx + 1);
        if idx <= split_line {
            break;
        }

        for n in options.drain() {
            let a = line.instruction.inverse(n);
            if line.condition.test(a) {
                next_options.insert(a);
            }

            if line.condition.inverse(n) {
                next_options.insert(n);
            }
        }

        if next_options.len() > 1024 * 1024 * 20 {
            panic!("reverse search overflow");
        }

        std::mem::swap(&mut options, &mut next_options);
    }

    let mut options: Vec<_> = options.into_iter().collect();
    options.sort_unstable();

    let mut count = 0;
    for r in ranges.iter() {
        let start_idx = options.partition_point(|n| *n < r.start);
        let end_idx = options.partition_point(|n| *n <= r.end);
        count += end_idx - start_idx;
    }

    count
}

#[derive(Debug, Copy, Clone)]
struct Line {
    instruction: Instruction,
    condition: Condition,
}

#[derive(Debug, Copy, Clone)]
struct LineParseErr;

impl FromStr for Line {
    type Err = LineParseErr;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim().get(6..).ok_or(LineParseErr)?;
        let (instruction, condition) = if let Some((instruction, condition)) = s.split_once(" if ")
        {
            let (rest, n) = condition.rsplit_once(" ").ok_or(LineParseErr)?;
            let n = n.parse().map_err(|_| LineParseErr)?;
            if rest.contains('<') {
                (instruction, Condition::LessThan(n))
            } else {
                (instruction, Condition::GreaterThan(n))
            }
        } else {
            (s, Condition::True)
        };

        let instruction = if instruction.contains(" - ") {
            let (n, _) = instruction.split_once(" - ").ok_or(LineParseErr)?;
            let n = n.parse().map_err(|_| LineParseErr)?;
            Instruction::Subtract(n)
        } else {
            let (_, n) = instruction.split_once(" + ").ok_or(LineParseErr)?;
            let n = n.parse().map_err(|_| LineParseErr)?;
            Instruction::Add(n)
        };

        Ok(Line {
            instruction,
            condition,
        })
    }
}

#[derive(Debug, Copy, Clone)]
enum Instruction {
    Add(i64),
    Subtract(i64),
}

impl Instruction {
    fn apply(&self, acc: i64) -> i64 {
        match *self {
            Instruction::Add(n) => acc + n,
            Instruction::Subtract(n) => n - acc,
        }
    }

    fn apply_range(&self, range: Range) -> Range {
        match *self {
            Instruction::Add(n) => {
                let start = range.start.saturating_add(n);
                let end = range.end.saturating_add(n);
                Range { start, end }
            }
            Instruction::Subtract(n) => {
                let end = n.saturating_sub(range.start);
                let start = n.saturating_sub(range.end);
                Range { start, end }
            }
        }
    }

    fn inverse(&self, acc: i64) -> i64 {
        match *self {
            Instruction::Add(n) => acc - n,
            Instruction::Subtract(n) => n - acc,
        }
    }
}

#[derive(Debug, Copy, Clone)]
struct Range {
    start: i64,
    end: i64,
}

impl Range {
    fn new() -> Self {
        Range {
            start: i64::MIN,
            end: i64::MAX,
        }
    }

    fn contains(&self, n: i64) -> bool {
        n >= self.start && n <= self.end
    }

    fn len(&self) -> u64 {
        self.end.abs_diff(self.start) + 1
    }
}

#[derive(Debug, Copy, Clone)]
enum Condition {
    True,
    LessThan(i64),
    GreaterThan(i64),
}

impl Condition {
    fn test(&self, acc: i64) -> bool {
        match *self {
            Condition::True => true,
            Condition::LessThan(n) => acc < n,
            Condition::GreaterThan(n) => acc > n,
        }
    }

    fn split_range(&self, range: Range) -> (Option<Range>, Option<Range>) {
        match *self {
            Condition::True => (Some(range), None),
            Condition::LessThan(n) => {
                if range.contains(n) {
                    let t = Range {
                        start: range.start,
                        end: n - 1,
                    };
                    let f = Range {
                        start: n,
                        end: range.end,
                    };

                    let t = (t.len() > 0).then_some(t);
                    let f = (f.len() > 0).then_some(f);

                    (t, f)
                } else if range.end < n {
                    (Some(range), None)
                } else {
                    (None, Some(range))
                }
            }
            Condition::GreaterThan(n) => {
                if range.contains(n) {
                    let t = Range {
                        start: n + 1,
                        end: range.end,
                    };
                    let f = Range {
                        start: range.start,
                        end: n,
                    };

                    let t = (t.len() > 0).then_some(t);
                    let f = (f.len() > 0).then_some(f);

                    (t, f)
                } else if range.start > n {
                    (Some(range), None)
                } else {
                    (None, Some(range))
                }
            }
        }
    }

    fn inverse(&self, acc: i64) -> bool {
        match *self {
            Condition::True => false,
            Condition::LessThan(n) => acc >= n,
            Condition::GreaterThan(n) => acc <= n,
        }
    }
}

#[test]
fn test() {
    let input = r#"acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359"#;

    assert_eq!(3545, part_one(input));
    assert_eq!(40, solve_part_two::<6>(input));
}
