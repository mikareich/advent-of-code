use std::{fs::File, io::Read};

type Id = usize;

const INPUT_PATH: &str = "./input.txt";
const K: u8 = 3;

/// Read input file and parses vector of usize ids.
fn read_input(path: &str) -> Option<Vec<Id>> {
    let mut file = File::open(path).ok()?;

    let mut input = String::new();
    file.read_to_string(&mut input).ok()?;

    let mut ids: Vec<Id> = vec![];
    for id in input.split_terminator("\n") {
        let id: Id = id.parse().ok()?;
        ids.push(id)
    }

    Some(ids)
}

/// Sort ids by occurence, in asc order.
fn sort_by_occurence(ids: Vec<Id>) -> Vec<(usize, Id)> {
    if ids.len() == 0 {
        return vec![];
    }

    let mut ids = ids;
    ids.sort();

    let mut frequencies: Vec<(usize, Id)> = vec![];

    let mut frequency: usize = 1;
    while frequency < ids.len() {
        if ids[frequency - 1] != ids[frequency] {
            frequencies.push((frequency as usize, ids[frequency - 1]));
            ids.splice(0..frequency, []);
            frequency = 1;
        } else {
            frequency += 1;
        }
    }

    frequencies.sort_by(|(frequency_a, _), (frequency_b, _)| frequency_a.cmp(frequency_b));

    frequencies
}

fn main() {
    let Some(ids) = read_input(INPUT_PATH) else {
        return;
    };

    let occurences = sort_by_occurence(ids);
    let ((_, a), (_, b), (_, c)) = (occurences[0], occurences[1], occurences[2]);

    println!("{}", a * b * c);
}
