mod telldus;

use std::fs::File;
use std::io::BufReader;
use std::io::Read;
use std::io::{self, BufRead};
use std::path::Path;
use std::time::Duration;
use clap::Parser;
use tokio::io::join;
use tokio::task;
use tokio_serial::SerialPort;

mod commands;

mod nexa{
pub fn arc(index:u8,turn_on:bool) -> String{

 fn code_tuple(mut code: u8) -> String {
        let mut s = String::new();
        for _ in 0..4 {
            if (code & 1) != 0 {
                s.push_str("$kk$");
            } else {
                s.push_str("$k$k");
            }
            code >>= 1;
        }
        s
    }

    let mut out = String::new();
    
    
    let int_house= (index & 0xF0) >> 4;
    let index = index & 0xF;

    out.push('S');
    out.push_str(&code_tuple(int_house));
    out.push_str(&code_tuple(index));

    if turn_on {
        out.push_str("$k$k$kk$$kk$$kk$$k+");
    }else{
        out.push_str("$k$k$kk$$kk$$k$k$k+");
    }
    println!("{out}");
    out
}
use std::collections::BTreeMap;

pub fn create_t_packet(msg: &[u8]) -> Vec<u8> {
    let mut times: BTreeMap<u8, u8> = BTreeMap::new();
    let mut data: Vec<u8> = Vec::new();
    let mut index: u8 = 0;

    for &ch in msg {
        if !times.contains_key(&ch) {
            times.insert(ch, index);
            index += 1;
            if times.len() > 4 {
                return Vec::new(); // same as ""
            }
        }
        data.push(times[&ch]);
    }

    // Reorder times
    let mut t0: u8 = 1;
    let mut t1: u8 = 1;
    let mut t2: u8 = 1;
    let mut t3: u8 = 1;

    for (&key, &value) in times.iter() {
        match value {
            0 => t0 = key,
            1 => t1 = key,
            2 => t2 = key,
            3 => t3 = key,
            _ => {}
        }
    }

    convert_s_to_t(t0, t1, t2, t3, &data)
}

fn convert_s_to_t(
    t0: u8,
    t1: u8,
    t2: u8,
    t3: u8,
    data: &[u8],
) -> Vec<u8> {
    let mut ret: Vec<u8> = Vec::new();

    // Header
    ret.push(b'T');
    ret.push(t0);
    ret.push(t1);
    ret.push(t2);
    ret.push(t3);

    if data.len() > 255 {
        return Vec::new(); // same as ""
    }

    ret.push(data.len() as u8);

    let mut data_byte: u8 = 0;

    for (i, &val) in data.iter().enumerate() {
        data_byte <<= 2;
        match val {
            1 => data_byte |= 1,
            2 => data_byte |= 2,
            3 => data_byte |= 3,
            _ => {} // 0 → no-op
        }

        if (i + 1) % 4 == 0 {
            ret.push(data_byte);
            data_byte = 0;
        }
    }

    // Handle remainder
    let rem = data.len() % 4;
    if rem != 0 {
        data_byte <<= rem * 2;
        ret.push(data_byte);
    }

    // Terminator
    ret.push(b'+');

    ret
}


}



#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {

    let config = commands::Config::parse();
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
        let mut i: u8 = 0;
        loop{
        //     for j in 0..=3{
        {
            i = i.wrapping_add(1);
            let _ = writer.write_all(&nexa::create_t_packet(nexa::arc(i,true).as_bytes()));
            tokio::time::sleep(Duration::from_millis(100)).await;
            let _ = writer.write_all(&nexa::create_t_packet(nexa::arc(i.wrapping_add(10),false).as_bytes()));
            tokio::time::sleep(Duration::from_millis(100)).await;
// let encoded: Vec<u8> = vec![
//     0x54, // 'T'
//     0x53, // 'S' (t0)
//     0x24, // '$' (t1)
//     0x6B, // 'k' (t2)
//     0x2B, // '+' (t3)
//     0x36, // length = 54

//     0x19, // [S $ k $]
//     0x99, // [k $ k $]
//     0x99,
//     0x99,
//     0x99,
//     0x99,
//     0x99,
//     0x99,
//     0x99, // nine total 0x99 bytes

//     0xA5, // [k k $ $]
//     0xA5,
//     0xA5, // three total 0xA5 bytes

//     0xB0, // remaining [k +] padded
//     0x2B, // '+'
// ];

//             let _ = writer.write_all(&encoded);

        }}
    });
    task_t_reader.await?;
    task_t_writer.await?;
    Ok(())
}
// #[tokio::task]
async fn from_telldus(mut reader: BufReader<Box<dyn SerialPort>>) -> Result<(), Box<dyn std::error::Error>> {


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
