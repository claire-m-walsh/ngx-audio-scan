use std::fs::{self, File};
use std::io::{BufRead, BufReader};
fn main() {
    let dir = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    for entry in fs::read_dir(dir).unwrap().flatten() {
        if let Ok(f) = File::open(entry.path()) {
            for line in BufReader::new(f).lines().map_while(Result::ok) {
                if line.contains(".flac") || line.contains(".mp3") { println!("{}", line); }
            }
        }
    }
}
#[allow(dead_code)]
fn trim_newlines(s: &str) -> &str { s.trim_end_matches(['\r', '\n']) }
