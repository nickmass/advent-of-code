use crate::HashSet;
use std::collections::VecDeque;

pub fn part_one(input: &str) -> u32 {
    let microwave = Microwave::new(input);
    microwave.search_outcomes::<3>()
}

pub fn part_two(input: &str) -> u32 {
    let microwave = Microwave::new(input);
    microwave.search_outcomes_unbound()
}

struct Microwave {
    buttons: Vec<Button>,
}

impl Microwave {
    fn new(input: &str) -> Self {
        let buttons = input
            .trim()
            .split(' ')
            .filter_map(|b| b.parse().ok())
            .collect();

        Self { buttons }
    }

    fn search_outcomes<const PRESSES: u32>(&self) -> u32 {
        let mut visited = HashSet::new();
        let mut unique = HashSet::new();
        let mut stack = VecDeque::new();
        stack.push_back((0, 0));

        while let Some((value, presses)) = stack.pop_front() {
            let presses = presses + 1;
            for button in self.buttons.iter() {
                let value = button.apply(value);
                unique.insert(value);
                if visited.insert((value, presses)) && presses < PRESSES {
                    stack.push_back((value, presses));
                }
            }
        }

        unique.into_iter().sum()
    }

    fn search_outcomes_unbound(&self) -> u32 {
        let mut visited = HashSet::new();
        let mut stack = VecDeque::new();
        stack.push_back(0);

        while let Some(value) = stack.pop_front() {
            for button in self.buttons.iter() {
                let value = button.apply(value);
                if visited.insert(value) {
                    stack.push_back(value);
                }
            }
        }

        visited.into_iter().sum()
    }
}

#[derive(Copy, Clone)]
enum Button {
    Append(u32),
    Mul(u32),
    Div(u32),
    Swap(u32, u32),
    Oct,
    Bksp,
}

impl Button {
    fn apply(&self, mut value: u32) -> u32 {
        let orig_value = value;
        let new_value = match *self {
            Button::Append(n) => value * 10 + n,
            Button::Mul(n) => value * n,
            Button::Div(n) => value / n,
            Button::Swap(check, replace) => {
                if value == 0 && check == 0 {
                    return replace;
                }

                let mut pos = 1;
                let mut res = 0;

                while value != 0 {
                    let n = value % 10;
                    if n == check {
                        res += replace * pos;
                    } else {
                        res += n * pos;
                    }
                    pos *= 10;
                    value /= 10;
                }

                res
            }
            Button::Oct => {
                let mut pos = 1;
                let mut res = 0;

                while value != 0 {
                    let n = value & 0x7;
                    res += n * pos;
                    pos *= 10;
                    value >>= 3;
                }

                res
            }
            Button::Bksp => value / 10,
        };

        if new_value > 9999 {
            orig_value
        } else {
            new_value
        }
    }
}

struct ButtonParseErr;

impl std::str::FromStr for Button {
    type Err = ButtonParseErr;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (_open, rest) = s.split_once('[').ok_or(ButtonParseErr)?;
        let (num, _close) = rest.split_once(']').ok_or(ButtonParseErr)?;
        if num == "oct" {
            Ok(Button::Oct)
        } else if num == "bksp" {
            Ok(Button::Bksp)
        } else if num.starts_with('*') {
            let num = num
                .get(1..)
                .and_then(|n| n.parse().ok())
                .ok_or(ButtonParseErr)?;
            Ok(Button::Mul(num))
        } else if num.starts_with('/') {
            let num = num
                .get(1..)
                .and_then(|n| n.parse().ok())
                .ok_or(ButtonParseErr)?;
            Ok(Button::Div(num))
        } else if let Some((left, right)) = num.split_once("->") {
            let left = left.parse().map_err(|_| ButtonParseErr)?;
            let right = right.parse().map_err(|_| ButtonParseErr)?;
            Ok(Button::Swap(left, right))
        } else if let Ok(num) = num.parse() {
            Ok(Button::Append(num))
        } else {
            Err(ButtonParseErr)
        }
    }
}

#[test]
fn test() {
    let input = r#"[9] [*9] [/2] [1->9] [oct] [bksp]"#;

    assert_eq!(4268, part_one(input));
    assert_eq!(35332647, part_two(input));
}

#[test]
fn test_button() {
    let but = Button::Append(3);
    assert_eq!(3, but.apply(0));
    assert_eq!(33, but.apply(3));
    let but = Button::Mul(11);
    assert_eq!(0, but.apply(0));
    assert_eq!(1353, but.apply(123));
    let but = Button::Div(7);
    assert_eq!(0, but.apply(0));
    assert_eq!(16, but.apply(118));
    assert_eq!(2, but.apply(16));
    assert_eq!(1, but.apply(7));
    assert_eq!(0, but.apply(1));
    let but = Button::Swap(1, 8);
    assert_eq!(808, but.apply(101));
    let but = Button::Swap(0, 5);
    assert_eq!(5, but.apply(0));
    assert_eq!(15, but.apply(10));
    assert_eq!(155, but.apply(100));
    assert_eq!(999, but.apply(999));
    let but = Button::Oct;
    assert_eq!(173, but.apply(123));
    assert_eq!(255, but.apply(173));
    assert_eq!(11, but.apply(9));
    let but = Button::Bksp;
    assert_eq!(2, but.apply(26));
    assert_eq!(0, but.apply(2));
    assert_eq!(0, but.apply(0));
}
