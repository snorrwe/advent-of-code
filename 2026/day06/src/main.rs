use arrayvec::ArrayVec;
use rustc_hash::{FxHashMap, FxHashSet};
use utils::{Grid, IVec2};

type Input = FxHashMap<i32, ArrayVec<i32, 4>>;

fn parse(input: &'_ str) -> Input {
    let mut output: std::collections::HashMap<i32, ArrayVec<i32, 4>, rustc_hash::FxBuildHasher> =
        FxHashMap::default();
    for line in input.lines() {
        let Some((from, to)) = line.split_once("-") else {
            continue;
        };
        let from: i32 = from.parse().unwrap();
        for x in to.split(',') {
            let to = x.parse().unwrap();

            output.entry(from).or_default().push(to);
            output.entry(to).or_default().push(from);
        }
    }
    output
}

fn main() {
    let input = std::fs::read_to_string("input.txt").unwrap();
    let input = parse(&input);

    for (k, v) in input.iter() {
        println!("{k} {}", v.len());
    }

    println!("{}", part1(&input));
    println!("{}", part2(&input));
}

fn unfold(graph: &Input, grid: &mut Grid<i32>, current: i32, current_pos: IVec2) -> bool {
    let mut todo = graph[&current].clone();

    let neighbours: ArrayVec<_, 4> = current_pos
        .ortho_neighbours()
        .into_iter()
        .filter(|x| grid.contains_point(*x))
        .map(|x| grid[x])
        .collect();

    let empty_neighbours: ArrayVec<_, 4> = current_pos
        .ortho_neighbours()
        .into_iter()
        .filter(|x| grid.contains_point(*x) && grid[*x] == -1)
        .collect();

    todo.retain(|x| !neighbours.contains(x));

    if empty_neighbours.len() < todo.len() {
        return false;
    }
}

fn part1(input: &Input) -> i32 {
    let corners: ArrayVec<_, 4> = input
        .iter()
        .filter(|(_, v)| v.len() == 2)
        .map(|(k, _)| *k)
        .collect();

    assert_eq!(corners.len(), 4);

    let mut grid = Grid::new(41, 41);
    grid.fill(-1i32);

    grid.insert(0, 0, corners[0]);

    todo!()
}

fn part2(input: &Input) -> i32 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = r#""#;

    #[test]
    fn test_p1() {
        let inp = parse(INPUT);
        let res = part1(&inp);

        assert_eq!(res, 42);
    }

    #[test]
    fn test_p2() {
        let inp = parse(INPUT);
        let res = part2(&inp);

        assert_eq!(res, 42);
    }
}
