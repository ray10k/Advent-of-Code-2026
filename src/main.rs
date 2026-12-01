use clap::{Parser, Subcommand};
use std::env::vars;
use std::time::Instant;

mod days;
mod varia;

#[derive(Parser, Debug)]
#[command(version, about)]
struct Args {
    #[command(subcommand)]
    action: Option<Action>,
}

#[derive(Subcommand, Debug)]
enum Action {
    #[command(
        name = "run-all",
        long_about = "Run each day in sequence. Checks the directory provided via the environment variable `AOC_INPUT_DIRECTORY`, or defaults to `./inputs/` if not specified, for the input-files. These files should be named `input-01.txt` through `input-12.txt`."
    )]
    ///Run all days in sequence, using the input files. Default action if none is specified.
    RunAll,
    #[command(name = "run")]
    ///Run one day, using the input files.
    RunDay {
        #[arg(value_parser = clap::value_parser!(u8).range(1..=12))]
        day: u8,
        #[arg(short = '1')]
        first_only: bool,
    },
    #[command(name = "test")]
    ///Run one day in test-mode, using the supplied test_input string instead of the "real" input.
    TestDay {
        #[arg(value_parser = clap::value_parser!(u8).range(1..=12))]
        day: u8,
        test_input: String,
        #[arg(short = '1')]
        test_first: bool,
        #[arg(short = '2')]
        test_second: bool,
    },
}

fn main() {
    println!("Hello, world!");
    let arguments = Args::parse();

    println!("Arguments: {arguments:?}");

    let input_path = vars()
        .into_iter()
        .find(|(key, _value)| key == "AOC_INPUT_DIRECTORY")
        .unwrap_or(("AOC_INPUT_DIRECTORY".into(), "./inputs".into()))
        .1;
    println!("Input path: {input_path}");

    match arguments.action {
        None | Some(Action::RunAll) => {
            for i in 1..=12 {
                let mut current_day = days::get_day(i).expect("Day somehow out of bounds.");
                let day_input_path = format!("{input_path}/day_{i:02}.txt");
                let start_instant = Instant::now();
                current_day.prepare(varia::DayInput::RunBoth {
                    input_path: day_input_path,
                });
                let end_instant = Instant::now();
                let duration = end_instant - start_instant;
                println!(
                    "Day {i} ran in {}:{:03} seconds.\nFirst result: {}\nSecond result: {}",
                    duration.as_secs(),
                    duration.as_millis(),
                    current_day.star_one().unwrap_or(" "),
                    current_day.star_two().unwrap_or(" ")
                );
            }
        }
        Some(Action::RunDay { day, first_only }) => {
            let mut current_day = days::get_day(day).expect("Day somehow out of bounds.");
            let day_input_path = format!("{input_path}/day_{day:02}.txt");
            let input = if first_only {
                varia::DayInput::RunOne {
                    input_path: day_input_path,
                }
            } else {
                varia::DayInput::RunBoth {
                    input_path: day_input_path,
                }
            };
            let start_instant = Instant::now();
            current_day.prepare(input);
            let end_instant = Instant::now();
            let duration = end_instant - start_instant;
            println!(
                "Day {day} ran in {}:{:03} seconds.\nFirst result: {}\nSecond result: {}",
                duration.as_secs(),
                duration.as_millis(),
                current_day.star_one().unwrap_or(" "),
                current_day.star_two().unwrap_or(" ")
            );
        }
        Some(Action::TestDay {
            day,
            test_input,
            test_first,
            test_second,
        }) => {
            let mut current_day = days::get_day(day).expect("Day somehow out of bounds.");
            let input = if test_first && test_second {
                varia::DayInput::TestBoth {
                    input_string: test_input,
                }
            } else if test_first {
                varia::DayInput::TestOne {
                    input_string: test_input,
                }
            } else if test_second {
                varia::DayInput::TestTwo {
                    input_string: test_input,
                }
            } else {
                println!(
                    "No test specified! Use the `-1` and/or `-2` flags to test specifically the first/second star, or even both!"
                );
                return;
            };
            let start_instant = Instant::now();
            current_day.prepare(input);
            let end_instant = Instant::now();
            let duration = end_instant - start_instant;
            println!(
                "Test for day {day} ran in {}:{:03} seconds.",
                duration.as_secs(),
                duration.as_millis()
            );
            if test_first {
                println!("First result: {:?}", current_day.star_one());
            }
            if test_second {
                println!("Second result: {:?}", current_day.star_two());
            }
        }
    }
}
