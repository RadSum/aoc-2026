use aoc2026::read_input_lines_into;
use itertools::Itertools;

fn by_count(input: &[u64]) -> Vec<u64> {
    input
        .iter()
        .copied()
        .sorted()
        .dedup_with_count()
        .sorted_by_key(|&(count, _)| count)
        .map(|(_, v)| v)
        .collect()
}

fn part1(input: &[u64]) -> u64 {
    by_count(input).iter().rev().take(3).product()
}

fn part2(input: &[u64]) -> u64 {
    by_count(input).iter().take(3).product()
}

fn main() {
    let input = read_input_lines_into::<u64>(1);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}
