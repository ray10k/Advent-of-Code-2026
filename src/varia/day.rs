pub(crate) enum DayInput {
    RunOne { input_path: String },
    RunBoth { input_path: String },
    TestOne { input_string: String },
    TestTwo { input_string: String },
    TestBoth { input_string: String },
}

pub(crate) trait Day {
    fn prepare(&mut self, input: DayInput);
    fn star_one(&self) -> Option<&str>;
    fn star_two(&self) -> Option<&str>;
}
