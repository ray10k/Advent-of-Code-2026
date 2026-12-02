use crate::varia::{Day, DayInput};
use std::fs::File;
use std::io::prelude::*;

#[derive(Default, Debug)]
pub(crate) struct Day02 {
    result_1: Option<String>,
    result_2: Option<String>,
}

#[derive(Debug,PartialEq, Eq, Copy, Clone)]
enum WaypointColor {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet
}

impl WaypointColor {
    fn distance(&self, other:&Self) -> usize {
        let mut step = *self;
        for i in 1..=6 {
            step = step.next();
            if &step == other {
                return i;
            }
        }
        panic!("Infinite loop.");
    }

    fn next(self) -> Self {
        match self {
            WaypointColor::Red => Self::Orange,
            WaypointColor::Orange => Self::Yellow,
            WaypointColor::Yellow => Self::Green,
            WaypointColor::Green => Self::Blue,
            WaypointColor::Blue => Self::Violet,
            WaypointColor::Violet => Self::Red,
        }
    }
}

impl Day for Day02 {
    fn prepare(&mut self, input: DayInput) {
        let to_test = input.to_test();
        let is_test = input.is_test();
        if is_test {
            //check if the whole color-loop works as expected.
            let mut current_c = WaypointColor::Red;
            print!("{current_c:?} ");
            for i in 1..=6 {
                current_c = current_c.next();
                print!("{i}, {current_c:?} ");
            }
            println!("");
        }
        let in_string = match input {
            DayInput::RunBoth { input_path } | DayInput::RunOne { input_path } => {
                let mut file_string = String::new();
                File::open(input_path).expect("Could not access file!").read_to_string(&mut file_string).expect("Could not read file!");
                file_string
            },
            DayInput::TestBoth { input_string } | DayInput::TestOne { input_string } | DayInput::TestTwo { input_string } => {
                input_string
            }
        };
        let instructions = parse(in_string);
        if to_test.0 {
            self.result_1 = Some(format!("{}",route_length(&instructions, is_test)));
        }
        if to_test.1 {
            todo!("Do star 2 here.");
        }
    }

    fn star_one(&self) -> Option<&str> {
        self.result_1.as_ref().map(|r| &r[..])
    }

    fn star_two(&self) -> Option<&str> {
        self.result_2.as_ref().map(|r| &r[..])
    }
}

fn parse(raw:String) -> Vec<WaypointColor> {
    let mut retval = Vec::with_capacity(raw.len());
    for c in raw.chars() {
        use WaypointColor::*;
        let color = match c {
            'r' => Red,
            'o' => Orange,
            'y' => Yellow,
            'g' => Green,
            'b' => Blue,
            'v' => Violet,
            _ => continue
        };
        retval.push(color);
    }
    retval
}

fn route_length(route:&Vec<WaypointColor>, verbose:bool) -> usize {
    use WaypointColor::*;
    //The puzzle explicitly says that the robot starts at red.
    let mut current_wp = Red;
    let mut distance = 0;
    if verbose {print!("{Red:?} ");}
    for step in route {
        if verbose {print!("{step:?} ");}
        distance += current_wp.distance(step);
        current_wp = *step;
    }
    if verbose {println!("");}
    return distance;
}