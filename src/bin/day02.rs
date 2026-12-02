use aoc2026::read_input;
use itertools::Itertools;

const START_WAYPOINT_IDX: i8 = waypoint_to_index('r');

const fn waypoint_to_index(w: char) -> i8 {
    match w {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Invalid character in input"),
    }
}

fn waypoint_distance(first: i8, second: i8) -> u64 {
    let length = (second - first).rem_euclid(6);
    match length {
        0 => 6,
        1..=5 => length as u64,
        _ => panic!("Invalid input"),
    }
}

fn part1(input: &[i8]) -> u64 {
    std::iter::once(&START_WAYPOINT_IDX)
        .chain(input)
        .tuple_windows()
        .map(|(&f, &s)| waypoint_distance(f, s))
        .sum()
}

fn part2(input: &[i8]) -> u64 {
    let mut res: u64 = 0;
    let counts = input.iter().counts();
    let mut last = START_WAYPOINT_IDX;
    for i in std::iter::once(0).chain((1..6).rev()) {
        if !counts.contains_key(&i) {
            continue;
        }
        res += waypoint_distance(last, i);
        res += ((counts.get(&i).unwrap() - 1) * 6) as u64;
        last = i;
    }
    res
}

fn main() {
    let input: Vec<i8> = read_input(2)
        .trim()
        .chars()
        .map(waypoint_to_index)
        .collect();
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}
