use crate::varia::{Day, DayInput};
use std::fs::File;
use std::io::prelude::*;
#[derive(Default, Debug)]
pub(crate) struct Day04 {
    result_1: Option<String>,
    result_2: Option<String>,
}

#[derive(Debug, Copy, Clone)]
enum PrintColor {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Unknown,
}

impl PartialEq for PrintColor {
    fn eq(&self, other: &Self) -> bool {
        //? == <any color> != <any color> == ?
        //This, to allow easier checking if a sequence 'matches' down the line.
        if let Self::Unknown = self {
            return true;
        } else if let Self::Unknown = other {
            return false;
        }
        core::mem::discriminant(self) == core::mem::discriminant(other)
    }
}

trait Barcode {
    fn unique_colors(self) -> Vec<PrintColor>;
}

impl<'a, T: Iterator<Item = &'a PrintColor>> Barcode for T {
    fn unique_colors(self) -> Vec<PrintColor> {
        let mut retval = Vec::new();
        for col in self {
            if let PrintColor::Unknown = col {
                continue;
            }
            if !retval.contains(col) {
                retval.push(*col);
            }
        }
        retval
    }
}

impl Day for Day04 {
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
        let barcodes = parse(in_string);
        if to_run.0 {
            self.result_1 = Some(format!("{}", minimal_instructions(&barcodes, is_test)));
        }
        if to_run.1 {
            let mega_bc: Vec<_> = barcodes.iter().flatten().map(|c| *c).collect();
            self.result_2 = Some(format! {"{}", minimal_instructions(&vec![mega_bc],is_test)});
        }
    }

    fn star_one(&self) -> Option<&str> {
        self.result_1.as_ref().map(|r| &r[..])
    }

    fn star_two(&self) -> Option<&str> {
        self.result_2.as_ref().map(|r| &r[..])
    }
}

fn parse(input: String) -> Vec<Vec<PrintColor>> {
    let mut retval = Vec::new();

    for barcode in input.lines() {
        let mut current_line = Vec::new();
        use PrintColor::*;
        for bar in barcode.chars() {
            current_line.push(match bar {
                'r' => Red,
                'o' => Orange,
                'y' => Yellow,
                'g' => Green,
                'b' => Blue,
                'v' => Violet,
                '?' => Unknown,
                _ => continue,
            });
        }
        retval.push(current_line);
    }

    retval
}

fn minimal_instructions(barcodes: &Vec<Vec<PrintColor>>, verbose: bool) -> usize {
    let mut retval = 0;

    'barcode: for bc in barcodes.iter() {
        if verbose {
            println!("Barcode: {bc:?}")
        }
        let unique_colors = bc.iter().unique_colors();

        if verbose {
            println!("Non-unknown, unique colors: {unique_colors:?}")
        }
        if unique_colors.len() == 0 {
            if verbose {
                println!("All bars unknown; any single color is valid.\n");
            }
            retval += 1;
            continue 'barcode;
        }
        if unique_colors.len() == 1 {
            if verbose {
                println!("One unique color found; {:?} is valid.\n", unique_colors[0]);
            }
            retval += 1;
            continue 'barcode;
        }
        if unique_colors.len() == bc.len() {
            if verbose {
                println!("Whole barcode is legible, and each color shows up once.\n")
            }
            retval += bc.len();
            continue 'barcode;
        }

        //The valid sequence must include at least as many steps as there are colors,
        //and at most a step for every bar in the barcode.
        for width in unique_colors.len()..bc.len() {
            let iterators: Vec<_> = (0..=width)
                .map(|offset| bc.iter().skip(offset).step_by(width))
                .collect();
            if iterators.into_iter().all(|it| {
                let collected = it.unique_colors();
                collected.len() == 0 || collected.len() == 1
            }) {
                if verbose {
                    println!("Found a valid interval of length {width}.\n")
                }
                retval += width;
                continue 'barcode;
            }
        }

        //Everything else failed; the 'shortest' possible combination must be the length of the barcode.
        if verbose {
            println!("Interval must be as long as the barcode; {}\n", bc.len())
        }
        retval += bc.len();
    }

    retval
}
