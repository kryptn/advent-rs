use advent::input_store;
use advent_toolbox::parser_helpers::just_numbers;
use itertools::Itertools;

const YEAR: usize = 2025;
const DAY: usize = 02;

/// selects digits by 'index' offset
/// given: 987654321
/// offset 0, digits 3 => 321
/// offset 1, digits 3 => 432
/// offset 2, digits 4 => 6543
fn digits_at(num: u64, offset: u32, digits: u32) -> usize {
    let without_top = num % 10u64.pow(digits + offset);
    let without_bottom = num % 10u64.pow(offset);
    ((without_top - without_bottom) / 10u64.pow(offset)) as usize
}

fn take_digits(num: u64, digits: u32) -> (u64, u64) {
    let taken = num % 10u64.pow(digits);
    let left = num / 10u64.pow(digits);
    (left, taken)
}

fn digit_chunks(num: u64, chunk_size: u32) -> Vec<usize> {
    let num_digits = (num as f64).log10().floor() as u32 + 1;
    let mut chunks = Vec::new();
    let mut remaining = num;
    for offset in (0..num_digits).step_by(chunk_size as usize) {
        let (_, chunk) = take_digits(remaining, chunk_size.min(num_digits - offset));
        chunks.push(chunk as usize);
        remaining /= 10u64.pow(chunk_size);
    }
    chunks.reverse();
    chunks
}

fn scan_for_repeats(num: u64) -> bool {
    let num_digits = (num as f64).log10().floor() as u32 + 1;
    for window_size in 1..=num_digits / 2 {
        if num_digits % window_size != 0 {
            continue;
        }
        for offset in 0..=(num_digits - 2 * window_size) {
            let first = digits_at(num, offset, window_size);
            let second = digits_at(num, offset + window_size, window_size);

            println!(
                "num: {}, window_size: {}, offset: {}, first: {}, second: {}, invalid: {}\n",
                num,
                window_size,
                offset,
                first,
                second,
                first == second
            );

            if first == second {
                return true;
            }
        }
    }
    false
}

fn is_invalid_id(num: u64) -> bool {
    let num_digits = (num as f64).log10().floor() as u32 + 1;
    // if num_digits % 2 != 0 {
    //     return false;
    // }
    let first_half = digits_at(num, 0, num_digits / 2);
    let second_half = digits_at(num, num_digits / 2, num_digits / 2);

    // println!(
    //     "Checking num: {}, num_digits: {}, first_half: {}, second_half: {}, is_invalid: {}",
    //     num,
    //     num_digits,
    //     first_half,
    //     second_half,
    //     first_half == second_half
    // );

    first_half == second_half
}

fn check_range(start: u64, end: u64) -> Vec<u64> {
    let mut invalid_ids = Vec::new();
    for num in start..=end {
        if scan_for_repeats(num) {
            invalid_ids.push(num);
        }
    }
    invalid_ids
}

fn main() {
    let input = input_store::get_input(YEAR, DAY);
    // let input = "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,1698522-1698528,446443-446449,38593856-38593862,565653-565659,824824821-824824827,2121212118-2121212124";

    let input: Vec<(u64, u64)> = just_numbers(&input)
        .chunks(2)
        .map(|chunk| (chunk[0], chunk[1]))
        .collect();

    println!("input ranges: {:?}", input);

    let part_1 = input
        .iter()
        .map(|(start, end)| *start..=*end)
        .flatten()
        .filter(|num| is_invalid_id(*num))
        .sum::<u64>();

    let part_1_v2 = "";
    // let part_1_v2 = input
    //     .iter()
    //     .map(|(start, end)| *start..=*end)
    //     .flatten()
    //     .filter(|num| {
    //         let num_digits = (*num as f64).log10().ceil() as u32;
    //         let chunks = digit_chunks(*num, num_digits / 2);
    //         num_digits%2 == 0 && chunks.len() == 2 && chunks[0] == chunks[1]
    //     })
    //     .sum::<u64>();

    let part_2 = input
        .iter()
        .inspect(|i| {
            dbg!(i);
        })
        .map(|(start, end)| *start..=*end)
        .flatten()
        .filter(|num| {
            let num_digits = (*num as f64).log10().ceil() as u32;
            (1..num_digits+1 / 2).any(|chunk_size| {
                if num_digits % chunk_size != 0 {
                    return false;
                }
                let chunks = digit_chunks(*num, chunk_size);
                println!(
                    "num: {}, num_digits: {}, chunk_size: {}, chunks: {:?}",
                    num, num_digits, chunk_size, chunks
                );

                let result = chunks.len() >= 2 && chunks.iter().unique().count() == 1;

                if result {
                    println!(
                        "num: {}, num_digits: {}, chunk_size: {}, chunks: {:?}, is_invalid: {}",
                        num, num_digits, chunk_size, chunks, result
                    );
                }
                result
            })
        })
        .sum::<u64>();

    println!("part_1 => {} v2 {}", part_1, part_1_v2);
    println!("part_2 => {}", part_2);
}

#[cfg(test)]
mod test {
    use super::*;
    use rstest::*;

    #[rstest]
    #[case(987654321, 0, 3, 321)]
    #[case(987654321, 1, 3, 432)]
    #[case(987654321, 2, 3, 543)]
    fn test_digits_at(
        #[case] num: u64,
        #[case] offset: u32,
        #[case] digits: u32,
        #[case] expected: usize,
    ) {
        assert_eq!(digits_at(num, offset, digits), expected);
    }

    #[rstest]
    #[case(123456, false)]
    #[case(123123, true)]
    #[case(1212, true)]
    #[case(11, true)]
    #[case(12, false)]
    #[case(12312, false)]
    fn test_scan_for_repeats(#[case] num: u64, #[case] expected: bool) {
        assert_eq!(scan_for_repeats(num), expected);
    }

    #[rstest]
    #[case(11, 22, 2)]
    #[rstest]
    #[case(11, 22, 2)] // Invalid IDs: 11, 22
    #[case(95, 115, 1)] // Invalid ID: 99
    #[case(998, 1012, 1)] // Invalid ID: 1010
    #[case(1188511880, 1188511890, 1)] // Invalid ID: 1188511885
    #[case(222220, 222224, 1)] // Invalid ID: 222222
    #[case(1698522, 1698528, 0)] // No invalid IDs
    #[case(446443, 446449, 1)] // Invalid ID: 446446
    #[case(38593856, 38593862, 1)] // Invalid ID: 38593859
    #[case(565653, 565659, 0)] // No invalid IDs
    #[case(824824821, 824824827, 0)] // No invalid IDs
    #[case(2121212118, 2121212124, 0)] // No invalid IDs
    #[trace]
    fn test_check_range(#[case] start: u64, #[case] end: u64, #[case] expected_len: usize) {
        let results = (start..=end)
            .filter(|num| is_invalid_id(*num))
            .collect::<Vec<u64>>();
        dbg!(&results);
        assert_eq!(results.len(), expected_len);
    }

    #[rstest]
    #[case(123456, 3, (123, 456))]
    #[case(987654, 2, (9876, 54))]
    #[case(12345, 1, (1234, 5))]
    #[case(12345, 5, (0, 12345))]
    fn test_take_digits(#[case] num: u64, #[case] digits: u32, #[case] expected: (u64, u64)) {
        assert_eq!(take_digits(num, digits), expected);
    }

    #[rstest]
    #[case(123456, 2, vec![12, 34, 56])]
    #[case(987654, 3, vec![987, 654])]
    #[case(12345, 1, vec![1, 2, 3, 4, 5])]
    #[case(12345, 5, vec![12345])]
    #[case(123456789, 4, vec![1, 2345, 6789])]
    fn test_digit_chunks(#[case] num: u64, #[case] chunk_size: u32, #[case] expected: Vec<usize>) {
        assert_eq!(digit_chunks(num, chunk_size), expected);
    }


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
