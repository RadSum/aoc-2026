use std::collections::HashSet;

use itertools::{Itertools, repeat_n};

#[derive(Debug, Clone, Copy)]
enum Button {
    Append(u8),
    Multiply(u8),
    Divide(u8),
    Change { from: u8, to: u8 },
    Octal,
    Backspace,
}

impl Button {
    fn from_str(s: &str) -> Button {
        let s = s.trim().trim_start_matches('[').trim_end_matches(']');

        match s {
            "oct" => Button::Octal,
            "bksp" => Button::Backspace,
            _ => {
                if let Some(n) = s.strip_prefix('*') {
                    Button::Multiply(n.parse().unwrap())
                } else if let Some(n) = s.strip_prefix('/') {
                    Button::Divide(n.parse().unwrap())
                } else if let Some((from, to)) = s.split_once("->") {
                    Button::Change {
                        from: from.parse().unwrap(),
                        to: to.parse().unwrap(),
                    }
                } else {
                    Button::Append(s.parse().unwrap())
                }
            }
        }
    }
}

fn apply_button(n: u64, button: Button) -> u64 {
    match button {
        Button::Append(a) => {
            if n == 0 {
                a as u64
            } else {
                n * 10 + a as u64
            }
        }
        Button::Multiply(m) => n * m as u64,
        Button::Divide(d) => n / d as u64,
        Button::Change { from, to } => {
            let s = n.to_string();
            s.replace(&from.to_string(), &to.to_string())
                .parse()
                .unwrap()
        }
        Button::Octal => format!("{n:o}").parse().unwrap(),
        Button::Backspace => n / 10,
    }
}

fn part1(input: &[Button]) -> u64 {
    let combinations: Vec<Vec<&Button>> = (0..=3)
        .flat_map(|k| repeat_n(input.iter(), k).multi_cartesian_product())
        .collect();

    let mut numbers: HashSet<u64> = HashSet::new();

    for combination in combinations {
        let mut number = 0u64;
        for button in combination {
            number = apply_button(number, *button);
        }
        numbers.insert(number);
    }

    numbers.iter().sum::<u64>()
}

fn part2(input: &[Button]) -> u64 {
    let mut numbers = HashSet::from([0u64]);

    let mut last_layer = vec![0u64];
    let mut last_count = 1;

    loop {
        let mut new_layer = Vec::new();
        for &number in &last_layer {
            for &button in input {
                let new_number = apply_button(number, button);
                if new_number < 10000 && numbers.insert(new_number) {
                    new_layer.push(new_number);
                }
            }
        }

        if numbers.len() == last_count {
            break;
        }
        last_layer = new_layer;
        last_count = numbers.len();
    }

    numbers.iter().sum::<u64>()
}

fn main() {
    let input: Vec<_> = aoc2026::read_input(5)
        .trim()
        .split_ascii_whitespace()
        .map(Button::from_str)
        .collect();
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}
