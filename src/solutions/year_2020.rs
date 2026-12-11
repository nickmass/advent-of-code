super::declare_days! {
    day_01: 1,
    day_02: 2,
    day_03: 3,
    day_04: 4,
    day_05: 5,
    day_06: 6,
    day_07: 7,
    day_08: 8,
    day_09: 9,
    day_10: 10,
    day_11: 11,
    day_12: 12,
    day_13: 13,
    day_14: 14,
    day_15: 15,
    day_16: 16,
    day_17: 17,
    day_18: 18,
    day_19: 19,
    day_20: 20,
    day_21: 21,
    day_22: 22,
    day_23: 23,
    day_24: 24,
    day_25: 25,
}

pub fn take_u64(s: &str) -> Option<(&str, u64)> {
    let mut index = 0;
    for c in s.chars() {
        if c.is_ascii_digit() {
            index += 1;
        } else {
            break;
        }
    }

    if index == 0 {
        None
    } else {
        let n = s[0..index].parse().ok();
        let remainder = &s[index..];
        n.map(|n| (remainder, n))
    }
}

pub fn take_token<'a>(s: &'a str, n: &str) -> Option<&'a str> {
    if n.len() > s.len() {
        None
    } else {
        let search = &s[0..n.len()];
        if search == n {
            Some(&s[n.len()..])
        } else {
            None
        }
    }
}

pub fn take_char(s: &str) -> Option<(&str, char)> {
    if !s.is_empty() {
        let c = s.chars().next().unwrap();
        Some((&s[1..], c))
    } else {
        None
    }
}

pub fn take_until<F: Fn(char) -> bool>(s: &str, f: F) -> Option<(&str, &str)> {
    let mut index = 0;
    for c in s.bytes() {
        if f(c as char) {
            break;
        }
        index += 1;
    }

    let (n, s) = s.split_at(index);
    Some((s, n))
}

#[test]
fn test_parse() {
    let s = "123abc";
    let (s, num) = take_u64(s).unwrap();
    assert_eq!(num, 123);
    assert_eq!(s, "abc");

    let s = "abc123";
    let n = take_u64(s);
    assert!(n.is_none());

    let s = "abc123";
    let s = take_token(s, "abc").unwrap();
    let (s, num) = take_u64(s).unwrap();
    assert_eq!(s, "");
    assert_eq!(num, 123);

    let s = "abc123";
    let s = take_token(s, "abc123efg");
    assert!(s.is_none());

    let s = "abc123";
    let (s, n) = take_until(s, |c| c.is_digit(10)).unwrap();
    assert_eq!(s, "123");
    assert_eq!(n, "abc");
}
