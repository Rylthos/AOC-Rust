use std::env;
use std::fs::File;
use std::io::prelude::*;
use std::path::Path;

pub fn get_input() -> Vec<String> {
    let args: Vec<String> = env::args().collect();

    read_file(&args[1])
}

pub fn read_file(path: &str) -> Vec<String> {
    let path = Path::new(path);
    let display = path.display();

    let mut file = match File::open(&path) {
        Err(err) => panic!("Couldn't open {}: {}", display, err),
        Ok(file) => file,
    };

    let mut s = String::new();
    match file.read_to_string(&mut s) {
        Err(err) => panic!("Couldn't read {}: {}", display, err),
        Ok(_) => (),
    }

    s.split("\n")
        .filter(|s| s.len() != 0)
        .map(|s| s.to_string())
        .collect()
}
