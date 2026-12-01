use std::{fmt::Debug, fs::read_to_string, str::FromStr};

pub fn read_input(day: u8) -> String {
    read_to_string(format!("inputs/day{day:02}.txt")).expect("missing input file")
}

pub fn read_input_lines_into<T>(day: u8) -> Vec<T>
where
    T: FromStr,
    T::Err: Debug,
{
    read_input(day)
        .lines()
        .map(|l| l.parse().expect("failed to parse line"))
        .collect()
}
