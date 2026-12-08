use crate::varia::{Day, DayInput};
use std::collections::HashSet;
use std::fs::File;
use std::io::prelude::*;

#[derive(Default, Debug)]
pub(crate) struct Day05 {
    result_1: Option<String>,
    result_2: Option<String>,
}

#[derive(Debug)]
enum FancyButton {
    Digit(u8),
    Multiply(u8),
    Divide(u8),
    Swap(u8, u8),
    Octal,
    Backspace,
}

impl FancyButton {
    fn perform_op(&self, initial: u16) -> u16 {
        match self {
            FancyButton::Digit(x) => initial.saturating_mul(10).saturating_add(*x as u16),
            FancyButton::Multiply(x) => initial.saturating_mul(*x as u16),
            FancyButton::Divide(x) => initial / (*x as u16),
            FancyButton::Swap(a, b) => {
                let a = char::from_digit(*a as u32, 10).unwrap();
                let b = char::from_digit(*b as u32, 10).unwrap();
                let target_str = format!("{b}");
                let str_rep = format!("{initial}").replace(a, &target_str[..]);
                str_rep.parse::<u16>().unwrap()
            }
            FancyButton::Octal => {
                let temp = format!("{initial:o}");
                let temp = temp.parse::<usize>().unwrap();
                if temp > 9999 {
                    10000
                } else {
                    (temp & 0xffff) as u16
                }
            }
            FancyButton::Backspace => initial / 10,
        }
    }
}

impl Day for Day05 {
    fn prepare(&mut self, input: DayInput) {
        let to_run = input.to_test();
        let is_test = input.is_test();

        let in_string;
        match input {
            DayInput::RunBoth { input_path } | DayInput::RunOne { input_path } => {
                let mut file_string = String::new();
                File::open(input_path)
                    .expect("Could not access file!")
                    .read_to_string(&mut file_string)
                    .expect("Could not read file!");
                in_string = file_string;
            }
            DayInput::TestBoth { input_string }
            | DayInput::TestOne { input_string }
            | DayInput::TestTwo { input_string } => {
                in_string = input_string;
            }
        }
        let buttons = read_buttons(in_string, is_test);
        if is_test {
            println!("{buttons:?}")
        }
        if to_run.0 {
            self.result_1 = Some(format!("{}", three_deep(&buttons, is_test)))
        }
        if to_run.1 {
            self.result_2 = Some(format!("{}", everything(&buttons, is_test)))
        }
    }

    fn star_one(&self) -> Option<&str> {
        self.result_1.as_ref().map(|r| &r[..])
    }

    fn star_two(&self) -> Option<&str> {
        self.result_2.as_ref().map(|r| &r[..])
    }
}

fn three_deep(input: &Vec<FancyButton>, verbose: bool) -> usize {
    let mut buffer: HashSet<u16> = HashSet::new();

    for one in input {
        for two in input {
            for three in input {
                if verbose {
                    print!("{one:?}, {two:?}, {three:?} -> ")
                }
                let display = one.perform_op(0);
                let display = two.perform_op(display);
                let display = three.perform_op(display);
                if verbose {
                    println!("{display}")
                }
                buffer.insert(display);
            }
        }
    }

    let retval = buffer.into_iter().sum::<u16>() as usize;

    retval
}

fn everything(input: &Vec<FancyButton>, verbose: bool) -> usize {
    let mut found: HashSet<u16> = HashSet::new();
    let mut to_check = Vec::new();
    to_check.push(0);

    while let Some(current) = to_check.pop() {
        if found.contains(&current) {
            continue;
        }
        if verbose {
            println!("Checking from {current}.")
        }
        found.insert(current);
        for btn in input.iter() {
            let sub_result = btn.perform_op(current);
            if sub_result > 9999 {
                continue;
            }
            to_check.push(sub_result);
        }
    }

    let total = found.into_iter().map(|x| x as usize).sum();

    total
}

fn read_buttons(input: String, verbose: bool) -> Vec<FancyButton> {
    let mut retval = Vec::new();
    let mut to_process = &input[..];

    loop {
        if verbose {
            println!("Scanning >{to_process}<")
        }
        let left = to_process.find('[');
        match left {
            Some(start) => {
                //first character of the button-contents is at start+1.
                let right = to_process.find(']').unwrap();
                let button_content = &to_process[start + 1..right];
                if verbose {
                    println!("Found button contents >{button_content}<")
                }
                let button = match button_content {
                    "bksp" => FancyButton::Backspace,
                    "oct" => FancyButton::Octal,
                    //48 is the codepoint for the digit '0'. Subtract to go from character to value.
                    _ if button_content.len() == 1 => {
                        FancyButton::Digit(button_content.bytes().nth(0).unwrap() - 48)
                    }
                    _ if button_content.len() == 4 => FancyButton::Swap(
                        button_content.bytes().nth(0).unwrap() - 48,
                        button_content.bytes().nth(3).unwrap() - 48,
                    ),
                    _ if button_content.starts_with('/') => {
                        FancyButton::Divide(button_content.bytes().nth(1).unwrap() - 48)
                    }
                    _ if button_content.starts_with('*') => {
                        FancyButton::Multiply(button_content.bytes().nth(1).unwrap() - 48)
                    }
                    _ => panic!("I give up."),
                };
                retval.push(button);
                to_process = &to_process[right + 1..];
            }
            None => break,
        }
    }

    retval
}
