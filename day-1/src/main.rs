use utils::{day::Day::Day1, read_input::read_input};

type Id = usize;

/// Read input file and parses vector of usize ids.
fn parse_ids() -> Option<Vec<Id>> {
    let input = String::from_utf8(read_input(Day1)?).ok()?;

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
    let Some(ids) = parse_ids() else {
        return;
    };

    let occurences = sort_by_occurence(ids);
    let ((_, a), (_, b), (_, c)) = (occurences[0], occurences[1], occurences[2]);

    println!("{}", a * b * c);
}
