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

pub fn part_two(_input: &str) -> u64 {
    0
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

    // todo: part 2
    //assert_eq!(40, part_two(input));
}
