mod telldus;

use clap::Parser;
use std::io::{BufRead, BufReader};
use std::time::Duration;
use tokio::task;
use tokio_serial::SerialPort;

mod commands;

mod nexa;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = commands::Config::parse();

    if config.dump {
        nexa::dump_tests();
    }

    let port = tokio_serial::new("/dev/tellstickDuo", 9600)
        .timeout(Duration::from_secs_f32(3600.0))
        .open()
        .expect("Failed to open port");

    let mut writer = port.try_clone()?;
    let reader: BufReader<Box<dyn SerialPort>> = BufReader::new(port);

    let task_t_reader = task::spawn(async move {
        let ans = from_telldus(reader).await;
        if let Err(e) = ans {
            println!("Error {e:?}");
        }
    });

    let task_t_writer = task::spawn(async move {
        let mut i: u8 = 255;
 
        loop {
            {
                i = i.wrapping_add(1);
                {
                    let i = i & 0x33;

                    let _ = writer.write_all(nexa::arc(i, false).as_bytes());
                    tokio::time::sleep(Duration::from_millis(1260)).await;
                    let _ = writer.write_all(nexa::arc(i, true).as_bytes());
                }
                tokio::time::sleep(Duration::from_millis(240)).await;
            }
        }
    });
    task_t_reader.await?;
    task_t_writer.await?;
    Ok(())
}
// #[tokio::task]
async fn from_telldus(
    mut reader: BufReader<Box<dyn SerialPort>>,
) -> Result<(), Box<dyn std::error::Error>> {
    loop {
        let mut buffer = Vec::new();
        reader.read_until(b'\n', &mut buffer)?;
        let len = buffer.len();
        if len >= 4 {
            let line = String::from_utf8_lossy(&buffer[2..len - 2]);
            let full = String::from_utf8_lossy(&buffer[0..len - 2]);
            println!("{full:?} {:?}", telldus::parse_me(&line));
        }
    }
}
