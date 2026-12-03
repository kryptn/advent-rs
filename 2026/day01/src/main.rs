use std::collections::HashMap;

use advent::input_store;
use advent_toolbox::parser_helpers::just_numbers;
use itertools::Itertools;

const YEAR: usize = 2026;
const DAY: usize = 1;

const TEST_INPUT: &str = r#"57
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

fn main() {

//     let input = r#"57
// 57
// 55
// 57
// 76
// 78
// 57
// 45
// 43
// 78
// 43
// 76
// 43
// 78
// 57
// 45
// 57
// 76
// 43
// 43
// 76
// "#;

    let input = input_store::get_input(YEAR, DAY);

    let ids: Vec<i32> = just_numbers(&input);
    let counts: HashMap<i32, usize> = ids.iter().fold(HashMap::new(), |mut acc, &id| {
        *acc.entry(id).or_insert(0) += 1;
        acc
    });

    let part_1 = counts
        .iter()
        .sorted_by(|a, b| b.1.cmp(a.1))
        .take(3)
        .fold(1, |acc, (&id, &_count)| acc * id);

    let part_2 = counts
        .iter()
        .sorted_by(|a, b| a.1.cmp(b.1))
        .take(3)
        .fold(1, |acc, (&id, &_count)| acc * id);

    println!("part_1 => {}", part_1);
    println!("part_2 => {}", part_2);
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
    #[case(TEST_INPUT, "186276")]
    fn p1_tests(#[case] given: &str, #[case] expected: &str) {
        assert_eq!(given, expected);
    }

    #[rstest]
    #[case(TEST_INPUT, "193050")]
    fn p2_tests(#[case] given: &str, #[case] expected: &str) {
        assert_eq!(given, expected);
    }
}
