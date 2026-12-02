pub(crate) enum DayInput {
    RunOne { input_path: String },
    RunBoth { input_path: String },
    TestOne { input_string: String },
    TestTwo { input_string: String },
    TestBoth { input_string: String },
}

impl DayInput {
    pub(crate) fn to_test(&self) -> (bool,bool) {
        match self {
            DayInput::RunOne { input_path: _ } => (true,false),
            DayInput::RunBoth { input_path: _ } => (true,true),
            DayInput::TestOne { input_string: _ } => (true,false),
            DayInput::TestTwo { input_string: _ } => (false,true),
            DayInput::TestBoth { input_string: _ } => (true,true),
        }
    }

    pub(crate) fn is_test(&self) -> bool {
        match self {
            DayInput::RunOne { input_path: _ } |
            DayInput::RunBoth { input_path:_  } => false,
            _ => true
        }
    }
}

pub(crate) trait Day {
    fn prepare(&mut self, input: DayInput);
    fn star_one(&self) -> Option<&str>;
    fn star_two(&self) -> Option<&str>;
}
