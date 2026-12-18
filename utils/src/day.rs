use std::{
    env,
    path::{self, Path, PathBuf},
};

pub enum Day {
    Day1,
    Day2,
    Day3,
    Day4,
    Day5,
    Day6,
    Day7,
    Day8,
    Day9,
    Day10,
    Day11,
    Day12,
}

impl Into<PathBuf> for Day {
    fn into(self) -> PathBuf {
        env::current_dir()
            .expect("Current dir should be assertable")
            .join(match self {
                Day::Day1 => "day-1",
                Day::Day2 => "day-2",
                Day::Day3 => "day-3",
                Day::Day4 => "day-4",
                Day::Day5 => "day-5",
                Day::Day6 => "day-6",
                Day::Day7 => "day-7",
                Day::Day8 => "day-8",
                Day::Day9 => "day-9",
                Day::Day10 => "day-10",
                Day::Day11 => "day-11",
                Day::Day12 => "day-12",
            })
    }
}
