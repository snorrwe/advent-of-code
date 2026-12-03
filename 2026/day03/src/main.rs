use utils::Grid;

type Input<'a> = Grid<u8>;

fn parse(input: &'_ str) -> Input<'_> {
    Grid::from_ascii_lines(input).unwrap()
}

fn main() {
    let input = std::fs::read_to_string("input.txt").unwrap();
    let input = parse(&input);

    println!("{}", part1(&input));
    println!("{}", part2(&input));
}

fn part1(input: &Input) -> i32 {
    let mut total = 0;

    for (y, row) in input.rows().enumerate() {
        for (x, _) in row.iter().enumerate().filter(|(_, c)| **c == b'#') {
            let to = (input.height - y).min(input.width - x);
            for d in 1..to {
                if input.get(x + d, y) == &b'#'
                    && input.get(x, y + d) == &b'#'
                    && input.get(x + d, y + d) == &b'#'
                {
                    total += 1;
                }
            }
        }
    }

    total
}

fn part2(input: &Input) -> i32 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_p1() {
        let tests = [
            (
                r#"#...#
.....
.....
.....
#...#"#,
                1,
            ),
            (
                r#".#..#
.....
.....
.#..#
....."#,
                1,
            ),
            (
                r#".....
.....
.##..
.##..
....."#,
                1,
            ),
            (
                r#"#.###
.##.#
##.##
.#.#.
.##.#"#,
                1,
            ),
        ];

        for (input, expected) in tests {
            let inp = parse(input);
            let res = part1(&inp);
            assert_eq!(res, expected, "{}", inp.as_char());
        }
    }
}
