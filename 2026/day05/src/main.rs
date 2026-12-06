use std::collections::HashSet;

use itertools::Itertools as _;
use regex::Regex;
use rustc_hash::{FxHashMap, FxHashSet};

type Input = Vec<Command>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Command {
    Digit(i8),
    Div(i8),
    Mul(i8),
    Replace { src: i8, dst: i8 },
    Oct,
    Bksp,
}

impl Command {
    pub fn apply(self, mut num: i32) -> i32 {
        match self {
            Command::Digit(i) => {
                num *= 10;
                num += i as i32;
            }
            Command::Div(i) => {
                num /= i as i32;
            }
            Command::Mul(i) => {
                num *= i as i32;
            }
            Command::Replace { src, dst } => {
                // FIXME: there must be a better way than the string cast
                let mut t = num.to_string();
                t = t.replace(src.to_string().as_str(), dst.to_string().as_str());
                num = t.parse().unwrap();
            }
            Command::Oct => {
                let t = format!("{num:o}");
                num = t.parse().unwrap();
            }
            Command::Bksp => {
                num /= 10;
            }
        }
        num
    }
}

fn parse(input: &'_ str) -> Input {
    let re = Regex::new(r#"\[((\d)|\*(\d)|/(\d)|(oct)|(bksp)|(\d)->(\d))\]"#).unwrap();

    let mut out = Vec::new();

    for m in re.captures_iter(input) {
        if let Some(d) = m.get(2) {
            out.push(Command::Digit(d.as_str().parse().unwrap()));
        }
        if let Some(d) = m.get(3) {
            out.push(Command::Mul(d.as_str().parse().unwrap()));
        }
        if let Some(d) = m.get(4) {
            out.push(Command::Div(d.as_str().parse().unwrap()));
        }
        if let (Some(src), Some(dst)) = (m.get(7), m.get(8)) {
            out.push(Command::Replace {
                src: src.as_str().parse().unwrap(),
                dst: dst.as_str().parse().unwrap(),
            });
        }
        if m.get(5).is_some() {
            out.push(Command::Oct);
        }
        if m.get(6).is_some() {
            out.push(Command::Bksp);
        }
    }

    out
}

fn main() {
    let input = std::fs::read_to_string("input.txt").unwrap();
    let input = parse(&input);

    println!("{}", part1(&input));
    println!("{}", part2(&input));
}

fn press_buttons(btns: &[Command], out: &mut HashSet<i32>) {
    let mut num = 0;
    for b in btns.iter().copied() {
        num = b.apply(num);
    }
    out.insert(num);
}

fn part1(input: &Input) -> i32 {
    let mut possible = HashSet::new();
    possible.insert(0);
    for i in input.iter() {
        press_buttons(&[*i], &mut possible);
    }
    for btns in input
        .iter()
        .copied()
        .array_combinations_with_replacement::<2>()
    {
        for btns in btns.iter().copied().permutations(2) {
            press_buttons(&btns, &mut possible);
        }
    }
    for btns in input
        .iter()
        .copied()
        .array_combinations_with_replacement::<3>()
    {
        for btns in btns.iter().copied().permutations(3) {
            press_buttons(&btns, &mut possible);
        }
    }

    possible.into_iter().sum()
}

fn apply_command_v2(mut num: i32, b: Command) -> Option<i32> {
    match b {
        Command::Digit(i) => {
            num *= 10;
            num += i as i32;
        }
        Command::Div(i) => {
            num /= i as i32;
        }
        Command::Mul(i) => {
            num *= i as i32;
        }
        Command::Replace { src, dst } => {
            // FIXME: there must be a better way than the string cast
            let mut t = num.to_string();
            t = t.replace(src.to_string().as_str(), dst.to_string().as_str());
            num = t.parse().unwrap();
        }
        Command::Oct => {
            let t = format!("{num:o}");
            num = t.parse().unwrap();
        }
        Command::Bksp => {
            num /= 10;
        }
    }
    debug_assert!(num >= 0);
    (num < 10000).then_some(num)
}

/// can this number be produced with these commands?
fn halts(
    btns: &[Command],
    target: i32,
    state: i32,
    memo: &mut FxHashMap<i32, bool>,
    visited: &mut FxHashSet<(i32, Command)>,
) -> bool {
    memo.insert(state, true);
    if target == state {
        return true;
    }

    for cmd in btns {
        if !visited.insert((state, *cmd)) {
            continue;
        }
        let Some(n) = apply_command_v2(state, *cmd) else {
            continue;
        };
        if n == state {
            // the button press is a noop
            continue;
        }
        let h = halts(btns, target, n, memo, visited);
        memo.insert(target, h);
        if h {
            return true;
        }
    }

    memo.insert(target, false);
    false
}

fn part2(input: &Input) -> i32 {
    let mut sum = 0;
    let mut memo = FxHashMap::default();
    let mut visited = FxHashSet::default();
    for k in (1..10000).rev() {
        visited.clear();
        if memo.contains_key(&k) || halts(input, k, 0, &mut memo, &mut visited) {
            sum += k;
        }
    }

    sum
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = r#"[9] [*9] [/2] [1->9] [oct] [bksp]"#;

    #[test]
    fn test_p1() {
        let inp = parse(INPUT);
        let res = part1(&inp);

        assert_eq!(res, 4268);
    }

    #[test]
    fn test_p2() {
        let inp = parse(INPUT);
        let res = part2(&inp);

        assert_eq!(res, 35332647);
    }
}
