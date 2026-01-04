mod telldus;

use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

fn main() {
    // File hosts must exist in current path before this produces output

    
    if let Ok(file) = File::open("/dev/tellstickDuo") {
        let lines = io::BufReader::new(file);
        // Consumes the iterator, returns an (Optional) String
        for line in lines.lines() {
            if let Ok(chiffer) = line {
                println!("{chiffer:?} {:?}", telldus::parse_line(&chiffer));
            }
        }
    }
}
