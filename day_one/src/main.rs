use std::{collections::HashMap, fs::File, io::Read, path::Path};

fn main() {
    let mut input_file = File::open(Path::new("input.txt")).unwrap();
    let mut file_contents = String::new();
    let _ = input_file.read_to_string(&mut file_contents);
    let ids = file_contents.split('\n').collect::<Vec<_>>();

    let mut unique_ids = HashMap::<usize, usize>::new();
    for id in ids {
        if let Ok(id) = id.parse::<usize>() {
            let existing_count = unique_ids.get(&id).unwrap_or(&(0 as usize));
            unique_ids.insert(id, *existing_count + 1 as usize);
        } else {
            continue;
        };
    }

    let mut sorted_by_count = unique_ids
        .into_iter()
        .filter(|(_, count)| *count >= 1)
        .collect::<Vec<_>>();
    sorted_by_count.sort_by_key(|(_, count)| *count);

    // most often
    dbg!(
        sorted_by_count
            .iter()
            .rev()
            .take(3)
            .fold(1, |init, (id, _)| { init * *id })
    );
    // least often
    dbg!(
        sorted_by_count
            .iter()
            .take(3)
            .fold(1, |init, (id, _)| { init * *id })
    );
}
