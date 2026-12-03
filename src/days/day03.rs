use crate::varia::{Day, DayInput};
use std::fs::File;
use std::io::prelude::*;

use std::collections::HashSet;

#[derive(Default, Debug)]
pub(crate) struct Day03 {
    result_1: Option<String>,
    result_2: Option<String>,
}

struct TreeMap {
    width: usize,
    height: usize,
    trees: HashSet<(usize, usize)>,
}

impl Day for Day03 {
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
        let tree_map = TreeMap::parse(in_string);
        if is_test {
            println!(
                "{}x{}\n{:?}",
                tree_map.width, tree_map.height, tree_map.trees
            );
        }
        if to_run.0 {
            self.result_1 = Some(format!("{}", tree_map.count_squares(is_test)));
        }
        if to_run.1 {
            self.result_2 = Some(format!("{}", tree_map.count_angled_squares(is_test)));
        }
    }

    fn star_one(&self) -> Option<&str> {
        self.result_1.as_ref().map(|r| &r[..])
    }

    fn star_two(&self) -> Option<&str> {
        self.result_2.as_ref().map(|r| &r[..])
    }
}

impl TreeMap {
    fn parse(input: String) -> Self {
        let mut trees = HashSet::new();

        let height = input.lines().count();
        let width = input
            .lines()
            .next()
            .expect("input did not have at least one line.")
            .len();

        for (y, row) in input.lines().enumerate() {
            for (x, character) in row.chars().enumerate() {
                if character == '#' {
                    trees.insert((x, y));
                }
            }
        }

        Self {
            width,
            height,
            trees,
        }
    }

    fn count_squares(&self, verbose: bool) -> usize {
        let mut retval = 0;
        //Idea: from each tree, track a diagonal that stops at the edge of the map.
        //Will require a lot of work, but could have been worse. Also~! If performance
        //becomes an issue, Rayon can parallelize this; the map only gets read, not written.
        for (x, y) in self.trees.iter() {
            //Step 1: figure out how many steps we are from the edge, not counting the current tile.
            let steps = (self.width - *x).min(self.height - *y) - 1;
            if verbose {
                println!("Scanning from {},{}. Diagonal is {} steps.", x, y, steps)
            }
            if steps == 0 {
                continue;
            }
            for i in 0..steps {
                //Step 2: for every tile along the diagonal, check if a tree is there.
                //If not, a square is impossible here.
                let x_ = x + i + 1;
                let y_ = y + i + 1;
                if !self.trees.contains(&(x_, y_)) {
                    continue;
                }
                //Step 3: Two diagonals have been found, now to check the other two.
                if self.trees.contains(&(*x, y_)) && self.trees.contains(&(x_, *y)) {
                    if verbose {
                        println!("Found a square from {}x{} to {}x{}!", x, y, x_, y_);
                    }
                    retval += 1;
                }
            }
        }
        retval
    }

    fn count_angled_squares(&self, verbose: bool) -> usize {
        let mut retval = 0;

        if verbose {
            println!(
                "Sanity check! true={} false={} false={}",
                bound_check(10, 3, 20),
                bound_check(5, 6, 100),
                bound_check(10, 3, 11)
            )
        }

        //Even when at an angle, a square has a property that can be tested for.
        //A square has a diagonal, connecting two opposing corners. That diagonal
        // has a midpoint. All four corners are the same distance from that midpoint,
        // and are at the same offsets horizontally/vertically from the midpoint.

        //For each tree, check every other tree (hello O(n^2), how are you?) and skip over
        //the ones that are above/to the left of the first tree.
        for (x, y) in self.trees.iter() {
            for (x_, y_) in self.trees.iter() {
                //Check x inclusive and y exclusive, to prevent squares at a 45 degree
                //angle from counting twice and to ensure we don't compare a tree to itself.
                if x > x_ || y >= y_ {
                    continue;
                }

                //bugfix: vertically aligned points break unless they are far enough apart.
                if x == x_ && (y_ - y) % 2 != 0 {
                    continue;
                }

                if verbose {
                    print!(
                        "Found a possible diagonal from {}x{} to {}x{}; ",
                        x, y, x_, y_
                    )
                }

                let d_x = x_ - x;
                let d_y = y_ - y;

                //Double the coordinates, since the midpoint of an odd length would be
                // at something.5
                let m_x = (x * 2) + d_x;
                let m_y = (y * 2) + d_y;

                if verbose {
                    println!("midpoint*2 at {m_x}x{m_y} and slopes of x:{d_x} and y:{d_y}")
                }

                if bound_check(m_x, d_y, self.width * 2) && bound_check(m_y, d_x, self.height * 2) {
                    //bugfix: the scaled-up locations should *never* have an odd number in either coordinate.
                    if (m_x + d_y) % 2 == 1 || (m_y + d_x) % 2 == 1 {
                        continue;
                    }
                    //All four points are in-bounds, so let's check if there are trees there.
                    let x_a = (m_x - d_y) / 2;
                    let y_a = (m_y + d_x) / 2;
                    let x_b = (m_x + d_y) / 2;
                    let y_b = (m_y - d_x) / 2;
                    if verbose {
                        print!("other corners at {}x{} and {}x{}. ", x_a, y_a, x_b, y_b);
                    }
                    if self.trees.contains(&(x_a, y_a)) && self.trees.contains(&(x_b, y_b)) {
                        retval += 1;
                        if verbose {
                            println!("Square confirmed.");
                        }
                    } else if verbose {
                        println!("");
                    }
                }
            }
        }
        retval
    }
}

fn bound_check(midpoint: usize, length: usize, maximum: usize) -> bool {
    if length > midpoint {
        return false;
    };
    if midpoint + length > maximum {
        return false;
    };
    true
}
