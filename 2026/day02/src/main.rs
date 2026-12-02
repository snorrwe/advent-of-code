#![cfg_attr(test, feature(ascii_char))]

fn main() {
    let input = std::fs::read_to_string("input.txt").unwrap();
    println!(
        "part1: {}",
        part1(input.lines().map(|l| l.trim().as_bytes()).next().unwrap())
    );
}

fn part1(input: &[u8]) -> i64 {
    let waypoints = b"roygbv";
    let mut cursor = 0;
    let mut total = 0;

    for c in input {
        loop {
            total += 1;
            cursor = (cursor + 1) % waypoints.len();
            if &waypoints[cursor] == c {
                break;
            }
        }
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
}
