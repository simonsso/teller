mod telldus;

use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;
use std::io::Read;
use std::time::Duration;
use std::io::BufReader;
use serialport::SerialPort;

fn main() -> Result<(), Box<dyn std::error::Error>>{
    // File hosts must exist in current path before this produces output
    let mut port = serialport::new("/dev/tellstickDuo", 9600).timeout(Duration::from_secs_f32(3600.0))
    .open()
    .expect("Failed to open port");

    let mut reader = BufReader::new(port);

    loop {
        let mut buffer = Vec::new();
        reader.read_until(b'\n', &mut buffer)?;
        let len = buffer.len();
        if len >= 4 { 
            let line = String::from_utf8_lossy(&buffer[2..len-2]);
            println!("{line:?} {:?}", telldus::parse_me(&line));
        }
    }
}
