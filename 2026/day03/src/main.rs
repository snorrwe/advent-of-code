use utils::{Grid, IVec2};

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
            total += count_squares_at_pos(input, IVec2::new(x as i32, y as i32), 0);
        }
    }

    total
}

fn count_squares_at_pos(input: &Input, pos: IVec2, max_y: i32) -> i32 {
    let mut total = 0;
    for dx in 1..(input.width as i32 - pos.x) {
        for dy in 0..=max_y {
            if is_square(pos, IVec2::new(dx, -dy), input) {
                total += 1;
            }
        }
    }
    total
}

/// assumes that pos is already checked and is '#'
///
// take dx, compute dy and d
// dy = rotate dx 90 degrees
// d = dx+dy
//
// check that all are '#'
fn is_square(pos: IVec2, dx: IVec2, input: &Input) -> bool {
    let dy = IVec2::new(dx.y, -dx.x);
    let d = dx + dy;

    input.contains_point(pos + dx)
        && input.contains_point(pos + dy)
        && input.contains_point(pos + d)
        && input[pos + dx] == b'#'
        && input[pos + dy] == b'#'
        && input[pos + d] == b'#'
}

fn part2(input: &Input) -> i32 {
    let mut total = 0;

    for (y, row) in input.rows().enumerate() {
        for (x, _) in row.iter().enumerate().filter(|(_, c)| **c == b'#') {
            total += count_squares_at_pos(input, IVec2::new(x as i32, y as i32), y as i32);
        }
    }

    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_p1() {
        let tests = [
            (
                r#"
#...#
.....
.....
.....
#...#"#,
                1,
            ),
            (
                r#"
.#..#
.....
.....
.#..#
....."#,
                1,
            ),
            (
                r#"
.....
.....
.##..
.##..
....."#,
                1,
            ),
            (
                r#"
#.###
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

    #[test]
    fn test_p2() {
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
                r#"
.#..#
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
                r#"
....#..
.......
#......
.......
......#
.......
..#....
"#,
                1,
            ),
            (
                r#"
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
"#,
                6,
            ),
            (
                r#"
#.###
.##.#
##.##
.#.#.
.##.#
"#,
                5,
            ),
            (
                r#"
#######
#######
#######
#######
#######
#######
#######
"#,
                196,
            ),
        ];

        for (input, expected) in tests {
            let inp = parse(input);
            let res = part2(&inp);
            assert_eq!(res, expected, "{}", inp.as_char());
        }
    }
}
