use crate::varia::{Day, DayInput};
use std::collections::HashMap;
use std::fs::File;
use std::io::prelude::*;

#[derive(Default, Debug)]
pub(crate) struct Day01 {
    result_1: Option<String>,
    result_2: Option<String>,
}

impl Day for Day01 {
    fn prepare(&mut self, input: DayInput) {
        match input {
            DayInput::RunOne { input_path } => {
                let mut input = String::new();
                File::open(input_path)
                    .expect("Input file not found!")
                    .read_to_string(&mut input)
                    .expect("Could not read input!");
                let lines = parse_input(input);
                let star_one = star_one(&lines);
                let result_one = star_one.into_iter().fold(1, |acc, x| acc * x.0);
                self.result_1 = Some(format!("{result_one}"));
            }
            DayInput::RunBoth { input_path } => {
                let mut input = String::new();
                File::open(input_path)
                    .expect("Input file not found!")
                    .read_to_string(&mut input)
                    .expect("Could not read input!");
                let lines = parse_input(input);
                let result_one = star_one(&lines).into_iter().fold(1, |acc, x| acc * x.0);
                let result_two = star_two(&lines).into_iter().fold(1, |acc, x| acc * x.0);
                self.result_1 = Some(format!("{result_one}"));
                self.result_2 = Some(format!("{result_two}"));
            }
            DayInput::TestOne { input_string } => {
                let lines = parse_input(input_string);
                println!("{lines:?}");
                let star_one = star_one(&lines);
                println!("{star_one:?}");
                let result_one = star_one.into_iter().fold(1, |acc, x| acc * x.0);
                println!("Result: {result_one}");
            }
            _ => (),
        }
    }

    fn star_one(&self) -> Option<&str> {
        self.result_1.as_ref().map(|r| &r[..])
    }

    fn star_two(&self) -> Option<&str> {
        self.result_2.as_ref().map(|r| &r[..])
    }
}

fn parse_input(input: String) -> Vec<usize> {
    let mut retval = Vec::with_capacity(2000);
    for line in input.lines() {
        if line.len() == 0 {
            continue;
        }
        retval.push(line.parse().expect("Not a number!"));
    }
    retval
}

fn star_one(parsed_input: &Vec<usize>) -> Vec<(usize, usize)> {
    let mut counter = HashMap::<usize, usize>::new();

    for number in parsed_input {
        *counter.entry(*number).or_default() += 1;
    }

    let mut top_3 = counter.into_iter().collect::<Vec<(usize, usize)>>();
    top_3.sort_by(|l, r| r.1.cmp(&l.1));
    top_3.into_iter().take(3).collect()
}

fn star_two(parsed_input: &Vec<usize>) -> Vec<(usize, usize)> {
    let mut counter = HashMap::<usize, usize>::new();

    for number in parsed_input {
        *counter.entry(*number).or_default() += 1;
    }

    let mut top_3 = counter.into_iter().collect::<Vec<(usize, usize)>>();
    top_3.sort_by(|l, r| l.1.cmp(&r.1));
    top_3.into_iter().take(3).collect()
}
