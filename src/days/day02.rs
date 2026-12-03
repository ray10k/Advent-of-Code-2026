use crate::varia::{Day, DayInput};
use std::fs::File;
use std::io::prelude::*;

#[derive(Default, Debug)]
pub(crate) struct Day02 {
    result_1: Option<String>,
    result_2: Option<String>,
}

#[derive(Debug, PartialEq, Eq, Copy, Clone)]
enum WaypointColor {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl WaypointColor {
    fn distance(&self, other: &Self) -> usize {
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
            Self::Red => Self::Orange,
            Self::Orange => Self::Yellow,
            Self::Yellow => Self::Green,
            Self::Green => Self::Blue,
            Self::Blue => Self::Violet,
            Self::Violet => Self::Red,
        }
    }

    fn prev(self) -> Self {
        match self {
            Self::Red => Self::Violet,
            Self::Orange => Self::Red,
            Self::Yellow => Self::Orange,
            Self::Green => Self::Yellow,
            Self::Blue => Self::Green,
            Self::Violet => Self::Blue,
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
                File::open(input_path)
                    .expect("Could not access file!")
                    .read_to_string(&mut file_string)
                    .expect("Could not read file!");
                file_string
            }
            DayInput::TestBoth { input_string }
            | DayInput::TestOne { input_string }
            | DayInput::TestTwo { input_string } => input_string,
        };
        let instructions = parse(in_string);
        if to_test.0 {
            self.result_1 = Some(format!("{}", route_length(&instructions, is_test)));
        }
        if to_test.1 {
            let instructions = rearrange(&instructions, is_test);
            self.result_2 = Some(format!("{}", route_length(&instructions, is_test)))
        }
    }

    fn star_one(&self) -> Option<&str> {
        self.result_1.as_ref().map(|r| &r[..])
    }

    fn star_two(&self) -> Option<&str> {
        self.result_2.as_ref().map(|r| &r[..])
    }
}

fn parse(raw: String) -> Vec<WaypointColor> {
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
            _ => continue,
        };
        retval.push(color);
    }
    retval
}

fn route_length(route: &Vec<WaypointColor>, verbose: bool) -> usize {
    use WaypointColor::*;
    //The puzzle explicitly says that the robot starts at red.
    let mut current_wp = Red;
    let mut distance = 0;
    if verbose {
        print!("{Red:?} ");
    }
    for step in route {
        if verbose {
            print!("{step:?} ");
        }
        distance += current_wp.distance(step);
        current_wp = *step;
    }
    if verbose {
        println!("");
    }
    return distance;
}

fn rearrange(route: &Vec<WaypointColor>, verbose: bool) -> Vec<WaypointColor> {
    let mut retval = Vec::with_capacity(route.len());
    let mut current_color = WaypointColor::Red;
    for _ in 0..6 {
        let count = route.iter().filter(|c| c == &&current_color).count();
        if verbose {
            println!("Found {count} instances of {current_color:?}");
        }
        for _ in 0..count {
            retval.push(current_color);
        }
        current_color = current_color.prev();
    }
    if verbose {
        println!("Rearranged route: {retval:?}");
    }
    retval
}
