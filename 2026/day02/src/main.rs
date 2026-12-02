use advent::input_store;
use itertools::Itertools;

const YEAR: usize = 2026;
const DAY: usize = 2;

fn reorder(program: &str) -> String {
    let priority = "rvbgyo";
    program
        .chars()
        .map(|c| (c, priority.find(c).unwrap()))
        .sorted_by_key(|&(_, index)| index)
        .map(|(c, _)| c)
        .collect::<String>()
}

fn step(from: usize, to: char) -> usize {
    let waypoints: &str = "roygbv";
    let from_index = from % 6;
    let to_index = waypoints.find(to).unwrap();

    let result = match (from_index, to_index) {
        (f, t) if f == t => 6,
        (f, t) if f < t => t - f,
        (f, t) if f > t => waypoints.len() - (f - t),
        _ => unreachable!(),
    };

    result
}

fn main() {
    let input = input_store::get_input(YEAR, DAY).trim().to_string();

    let mut position = 0;

    for c in input.chars() {
        position += step(position, c);
    }

    let reordered_input = reorder(&input);

    let mut reordered_position = 0;
    for c in reordered_input.chars() {
        reordered_position += step(reordered_position, c);
    }

    println!("part_1 => {}", position);
    println!("part_2 => {}", reordered_position);
}

#[cfg(test)]
mod test {
    use super::*;
    use rstest::*;

    #[test]
    fn do_test() {
        assert_eq!(2, 2);
    }

    #[rstest]
    #[case("ADVENT", "ADVENT")]
    fn p1_tests(#[case] given: &str, #[case] expected: &str) {
        assert_eq!(given, expected);
    }

    #[rstest]
    #[case("ADVENT", "ADVENT")]
    fn p2_tests(#[case] given: &str, #[case] expected: &str) {
        assert_eq!(given, expected);
    }
}
