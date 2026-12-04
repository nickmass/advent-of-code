pub fn part_one(input: &str) -> usize {
    let lines = input.trim().lines();
    let mut total_cost = 0;
    let mut buf = Vec::new();
    let mut test_buf = Vec::new();
    for line in lines {
        let barcode = Barcode::new(&mut buf, line);
        total_cost += barcode.cost(&mut test_buf);
    }

    total_cost
}

pub fn part_two(input: &str) -> usize {
    let mut buf = Vec::new();
    let mut test_buf = Vec::new();
    let barcode = Barcode::new(&mut buf, input);
    barcode.cost(&mut test_buf)
}

#[derive(Copy, Clone, PartialEq, Eq)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Unknown,
}

struct ColorParseErr;

impl TryFrom<u8> for Color {
    type Error = ColorParseErr;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        let c = match value {
            b'r' => Color::Red,
            b'o' => Color::Orange,
            b'y' => Color::Yellow,
            b'g' => Color::Green,
            b'b' => Color::Blue,
            b'v' => Color::Violet,
            b'?' => Color::Unknown,
            _ => return Err(ColorParseErr),
        };

        Ok(c)
    }
}

struct Barcode<'a> {
    code: &'a mut Vec<Color>,
}

impl<'a> Barcode<'a> {
    fn new(code: &'a mut Vec<Color>, line: &str) -> Self {
        let line = line.as_bytes();
        code.clear();
        for &b in line {
            if b == b'\n' {
                continue;
            }

            let Ok(c) = Color::try_from(b) else {
                break;
            };

            code.push(c);
        }

        Self { code }
    }

    fn cost(&self, test_buf: &mut Vec<Color>) -> usize {
        'outer: for cost in 1..self.code.len() {
            test_buf.clear();
            test_buf.extend_from_slice(&self.code[0..cost]);

            for inner_slice in self.code[cost..].chunks(cost) {
                for (t_c, c) in test_buf.iter_mut().zip(inner_slice) {
                    match (*t_c, *c) {
                        (_, Color::Unknown) => (),
                        (Color::Unknown, _) => *t_c = *c,
                        _ if t_c != c => continue 'outer,
                        _ => (),
                    }
                }
            }

            return cost;
        }

        self.code.len()
    }
}

#[test]
fn test() {
    let input = r#"rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???"#;

    assert_eq!(16, part_one(input));

    let input = r#"rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r"#;

    assert_eq!(16, part_two(input));
}
