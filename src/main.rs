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
            if (code & 1) == 1 {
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
//                       $k$k $kk$ $k k$$k $k$k
    // out.push_str("$k$k$k$k$k$k");
    if turn_on {
        out.push_str("$k$k$kk$$kk$$kk$$k$k}+");
    }else{
        out.push_str("$k$k$kk$$kk$$k$k$k$k}+");
    }
    println!("{out} {}", out.len());
    out.push_str("\r\n");
    out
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
        let _ = writer.write_all(b"S$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+}"); //GOOD
                    tokio::time::sleep(Duration::from_millis(1000)).await;

        let _ = writer.write_all(b"V");
        let _ = writer.write_all(b"S$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+}"); //GOOD
                    tokio::time::sleep(Duration::from_millis(1000)).await;


        loop{
        //     for j in 0..=3{
        {
            // i = i.wrapping_add(1);
            // {
            //     let i = i & 0x33;
                
            //     let _ = writer.write_all(&nexa::arc(i,true).as_bytes());
                
            //     tokio::time::sleep(Duration::from_millis(260)).await;
                
            //     let _ = writer.write_all(&nexa::arc(i.wrapping_add(10),false).as_bytes());
                
            // }
            tokio::time::sleep(Duration::from_millis(240)).await;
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
            let full = String::from_utf8_lossy(&buffer[0..len - 2]);
            println!("{full:?} {:?}", telldus::parse_me(&line));
        }
    }
}
