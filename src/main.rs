mod telldus;

use std::fs::File;
use std::io::BufReader;
use std::io::Read;
use std::io::{self, BufRead};
use std::path::Path;
use std::time::Duration;
use tokio::io::join;
use tokio::task;
use tokio_serial::SerialPort;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let t = task::spawn(async move {
        let ans = from_telldus().await;
        if let Err(e) = ans {
            println!("Error {e:?}");
        }
    });
    t.await?;
    Ok(())
}
// #[tokio::task]
async fn from_telldus() -> Result<(), Box<dyn std::error::Error>> {
    let port = tokio_serial::new("/dev/tellstickDuo", 9600)
        .timeout(Duration::from_secs_f32(3600.0))
        .open()
        .expect("Failed to open port");

    let mut reader = BufReader::new(port);

    loop {
        let mut buffer = Vec::new();
        reader.read_until(b'\n', &mut buffer)?;
        let len = buffer.len();
        if len >= 4 {
            let line = String::from_utf8_lossy(&buffer[2..len - 2]);
            println!("{line:?} {:?}", telldus::parse_me(&line));
        }
    }
}
