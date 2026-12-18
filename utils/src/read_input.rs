use crate::day::Day;
use std::{
    fs::File,
    io::{BufReader, Read},
    path::PathBuf,
};

const INPUT_FILENAME: &str = "input.txt";

/// Reads the input.txt file as byte-string for the given day.
pub fn read_input(module: Day) -> Option<Vec<u8>> {
    let path = Into::<PathBuf>::into(module).join(INPUT_FILENAME);
    let mut reader = BufReader::new(File::open(path).ok()?);

    let mut content: Vec<u8> = Vec::new();
    reader.read_to_end(&mut content).ok()?;

    Some(content)
}
