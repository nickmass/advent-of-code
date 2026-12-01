pub fn part_one(input: &str) -> u32 {
    solve(input, |c| std::cmp::Reverse(c))
}

pub fn part_two(input: &str) -> u32 {
    solve(input, |c| c)
}

fn solve<F: Fn(u32) -> K, K: Ord>(input: &str, sort_fn: F) -> u32 {
    let mut lines: Vec<u32> = input
        .trim()
        .lines()
        .filter_map(|l| l.parse().ok())
        .collect();

    lines.sort_unstable();

    let mut counts = Vec::with_capacity(lines.len());

    for i in lines {
        if let Some((n, count)) = counts.last_mut()
            && *n == i
        {
            *count += 1;
        } else {
            counts.push((i, 1));
        }
    }

    counts.sort_unstable_by_key(|(_, c)| sort_fn(*c));

    counts.iter().take(3).map(|(n, _)| *n).product()
}

#[test]
fn test() {
    let input = r#"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76"#;

    assert_eq!(186276, part_one(input));
    assert_eq!(193050, part_two(input));
}
