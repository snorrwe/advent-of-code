use std::collections::HashSet;

use itertools::Itertools as _;
use regex::Regex;

type Input = Vec<Command>;

#[derive(Debug, Clone, Copy)]
enum Command {
    Digit(i8),
    Div(i8),
    Mul(i8),
    Replace { src: i8, dst: i8 },
    Oct,
    Bksp,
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

fn part2(input: &Input) -> i32 {
    todo!()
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

        assert_eq!(res, 42);
    }
}
