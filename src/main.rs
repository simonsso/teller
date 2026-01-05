mod telldus;

use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;
use std::io::Read;
use std::time::Duration;

fn main() -> Result<(), Box<dyn std::error::Error>>{
    // File hosts must exist in current path before this produces output
    let mut port = serialport::new("/dev/tellstickDuo", 9600).timeout(Duration::from_secs_f32(3600.0))
    .open()
    .expect("Failed to open port");

    let mut serial_buf: Vec<u8> = vec![0; 4096];

    // port.read
    while port.read(serial_buf.as_mut_slice())? > 0 {
        let s = String::from_utf8_lossy(&serial_buf);
        println!("Received: {}", s);
        for line in s.lines() {
            println!("{line:?} {:?}", telldus::parse_line(line));
        }
    };
    Ok(())
}
