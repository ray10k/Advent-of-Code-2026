use crate::varia::{Day, DayInput};

#[derive(Default, Debug)]
pub(crate) struct Day06 {
    result_1: Option<String>,
    result_2: Option<String>,
}

impl Day for Day06 {
    fn prepare(&mut self, input: DayInput) {}

    fn star_one(&self) -> Option<&str> {
        self.result_1.as_ref().map(|r| &r[..])
    }

    fn star_two(&self) -> Option<&str> {
        self.result_2.as_ref().map(|r| &r[..])
    }
}
