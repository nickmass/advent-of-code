pub fn part_one(input: &str) -> String {
    let params = Params::new(input).unwrap();
    build_password::<0>(&params)
}

pub fn part_two(input: &str) -> String {
    let params = Params::new(input).unwrap();
    let steps = count_steps::<100000000000000>(&params).expect("unable to find required steps");
    build_big_password::<100000000000000>(&params, steps).expect("unable to build password")
}

fn build_password<const EXTEND: usize>(params: &Params<'_>) -> String {
    let start = params.start + EXTEND;
    let total_len = start + params.len;
    let mut temp: Vec<u8> = Vec::new();
    let mut password = Vec::from(params.seed);
    password.reserve(total_len);

    for n in 1.. {
        temp.clear();
        temp.extend(password.iter().skip(n - 1).take(n).copied());
        password.extend(temp.iter().rev().copied());

        if password.len() >= total_len {
            break;
        }

        if password.len() > 1024 * 1024 * 100 {
            panic!("password too big");
        }
    }

    let s = password[start..total_len].to_vec();
    String::from_utf8(s).unwrap()
}

fn count_steps<const EXTEND: usize>(params: &Params<'_>) -> Option<usize> {
    let target_idx = params.start + EXTEND + params.len;
    let mut len = params.seed.len();
    for n in 1.. {
        len += n;
        if len >= target_idx {
            return Some(n);
        }
    }

    None
}

fn build_big_password<const EXTEND: usize>(params: &Params<'_>, steps: usize) -> Option<String> {
    let start = params.start + EXTEND;
    let mut temp: Vec<u8> = Vec::with_capacity(steps);
    let mut password = Vec::from(params.seed);
    password.reserve(steps * 2);

    for n in 1.. {
        temp.clear();
        temp.extend(password.iter().skip(n - 1).take(n).copied());
        password.extend(temp.iter().rev().copied());

        if password.len() > steps * 2 {
            break;
        }

        if password.len() > 1024 * 1024 * 100 {
            panic!("password too big");
        }
    }

    let mut cursor = Cursor::new(params.seed.len());
    let mut result = Vec::new();
    for _ in 1.. {
        cursor.step();

        if cursor.fill(&password, &mut result, start, params.len) {
            return String::from_utf8(result).ok();
        }
    }

    None
}

struct Cursor {
    step: usize,
    input_idx: usize,
    output_idx: usize,
    last_step: usize,
}

impl Cursor {
    fn new(seed_len: usize) -> Self {
        Self {
            step: 0,
            input_idx: 0,
            output_idx: seed_len,
            last_step: 0,
        }
    }

    fn step(&mut self) {
        self.last_step = self.step;
        self.step += 1;
        self.input_idx += 1;
        self.output_idx += self.last_step;
    }

    fn read_input(&self, input: &[u8]) -> impl Iterator<Item = u8> {
        input[self.input_idx..self.input_idx + self.step]
            .iter()
            .copied()
            .rev()
    }

    fn at_idx(&self, target_idx: usize) -> bool {
        self.output_idx + self.last_step >= target_idx
    }

    fn fill(
        &mut self,
        input: &[u8],
        output: &mut Vec<u8>,
        target_idx: usize,
        max_len: usize,
    ) -> bool {
        if self.at_idx(target_idx) {
            for (b, idx) in self.read_input(input).zip(self.output_idx..) {
                if idx > target_idx {
                    output.push(b);
                    if output.len() >= max_len {
                        return true;
                    }
                }
            }
        }

        false
    }
}

#[derive(Debug)]
struct Params<'a> {
    seed: &'a [u8],
    start: usize,
    len: usize,
}

impl<'a> Params<'a> {
    fn new(input: &'a str) -> Option<Self> {
        let mut input = input.trim().lines();
        let seed_line = input.next()?;
        let start_line = input.next()?;
        let len_line = input.next()?;
        let (_, seed) = seed_line.rsplit_once(' ')?;
        let (_, start) = start_line.rsplit_once(' ')?;
        let (_, len) = len_line.rsplit_once(' ')?;

        let seed = seed.as_bytes();
        let start = start.parse::<usize>().ok()? - 1;
        let len = len.parse().ok()?;

        Some(Self { seed, start, len })
    }
}

#[test]
fn test() {
    let input = r#"Seed: abcde
Password start: 60
Password length: 8"#;

    assert_eq!("dceacbed", part_one(input));
    assert_eq!("edebcaac", part_two(input));
}
