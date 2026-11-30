pub mod day01;
pub mod day02;
pub mod day03;
pub mod day04;
pub mod day05;
pub mod day06;
pub mod day07;
pub mod day08;
pub mod day09;
pub mod day10;
pub mod day11;
pub mod day12;

pub(crate) use day01::Day01;
pub(crate) use day02::Day02;
pub(crate) use day03::Day03;
pub(crate) use day04::Day04;
pub(crate) use day05::Day05;
pub(crate) use day06::Day06;
pub(crate) use day07::Day07;
pub(crate) use day08::Day08;
pub(crate) use day09::Day09;
pub(crate) use day10::Day10;
pub(crate) use day11::Day11;
pub(crate) use day12::Day12;

pub(crate) fn get_day(day: u8) -> Option<Box<dyn crate::varia::Day>> {
    match day {
        1 => Some(Box::new(Day01::default())),
        2 => Some(Box::new(Day02::default())),
        3 => Some(Box::new(Day03::default())),
        4 => Some(Box::new(Day04::default())),
        5 => Some(Box::new(Day05::default())),
        6 => Some(Box::new(Day06::default())),
        7 => Some(Box::new(Day07::default())),
        8 => Some(Box::new(Day08::default())),
        9 => Some(Box::new(Day09::default())),
        10 => Some(Box::new(Day10::default())),
        11 => Some(Box::new(Day11::default())),
        12 => Some(Box::new(Day12::default())),
        _ => None,
    }
}
