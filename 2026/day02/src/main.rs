#![cfg_attr(test, feature(ascii_char))]

fn main() {
    let input = std::fs::read_to_string("input.txt").unwrap();
    println!(
        "part1: {}",
        part1(input.lines().map(|l| l.trim().as_bytes()).next().unwrap())
    );
    println!(
        "part2: {}",
        part2(input.lines().map(|l| l.trim().as_bytes()).next().unwrap())
    );
}

static WAYPOINTS: &[u8] = b"roygbv";

fn part1(input: &[u8]) -> i64 {
    let mut cursor = 0;
    let mut total = 0;

    for c in input {
        total += distance_to_next(&mut cursor, *c);
    }

    total
}

fn distance_to_next(cursor: &mut usize, next: u8) -> i64 {
    let mut total = 0;
    loop {
        total += 1;
        *cursor = (*cursor + 1) % WAYPOINTS.len();
        if WAYPOINTS[*cursor] == next {
            break;
        }
    }
    total
}

fn part2(input: &[u8]) -> i64 {
    let mut cursor = 0;
    let mut total = 0;

    // char, cursor after moving
    let mut input = input.to_vec();

    while !input.is_empty() {
        input.sort_unstable_by_key(|c| {
            let mut cursor = cursor;
            distance_to_next(&mut cursor, *c)
        });

        let next = input.pop().unwrap();
        total += distance_to_next(&mut cursor, next);
    }

    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        for (input, expected) in [(b"roygbv", 11), (b"vbgyor", 30), (b"vvvvvv", 35)] {
            let result = part1(input.as_slice());
            assert_eq!(result, expected, "{}", input.as_ascii().unwrap().as_str());
        }
    }

    #[test]
    fn test_part2() {
        for (input, expected) in [
            (b"vrvbvg".as_slice(), 33),
            (b"groovyyoyo", 55),
            (b"roygbvroygbvroygbv", 103),
        ] {
            let result = part2(input);
            assert_eq!(result, expected, "{}", input.as_ascii().unwrap().as_str());
        }
    }
}
