mod telldus;

use clap::Parser;
use std::io::{BufRead, BufReader};
use std::time::Duration;
use tokio::task;
use tokio_serial::SerialPort;

mod commands;

mod nexa;
use tokio_sync::mpsc;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = commands::Config::parse();

    let (tx, mut rx) = mpsc::channel::<usize>(100);

    if config.dump {
        nexa::dump_tests();
    }

    let port = tokio_serial::new("/dev/tellstickDuo", 9600)
        .timeout(Duration::from_secs_f32(3600.0))
        .open()
        .expect("Failed to open port");

    let mut writer = port.try_clone()?;

    // One shot.
    if let Some(index) = config.nexaoff {
        let _ = writer.write_all(&nexa::arc(index, nexa::NexaSwitch::TurnOff));
        return Ok(());
    }
    if let Some(index) = config.nexaon {
        let _ = writer.write_all(&nexa::arc(index, nexa::NexaSwitch::TurnOn));
        return Ok(());
    }
    let reader: BufReader<Box<dyn SerialPort>> = BufReader::new(port);

    let task_t_reader = task::spawn(async move {
        let ans = from_telldus(reader, tx).await;
        if let Err(e) = ans {
            println!("Error {e:?}");
        }
    });

    let task_mqtt_reader = task::spawn(async move {
        let e = mqtt_hello().await;
        println!("Hello Error: {e:?}")
    });
    let task_mqtt_writer = task::spawn(async move {
        mqtt_write_task();
    });

    let task_t_writer = task::spawn(async move {
        let mut i: u8 = 255;
        if config.wardial {
            loop {
                {
                    i = i.wrapping_add(1);
                    {
                        let i = i & 0x33;

                        let _ = writer.write_all(&nexa::arc(
                            nexa::NexaCode::from(i),
                            nexa::NexaSwitch::TurnOff,
                        ));
                        tokio::time::sleep(Duration::from_millis(1260)).await;
                        let _ = writer.write_all(&nexa::arc(
                            nexa::NexaCode::from(i),
                            nexa::NexaSwitch::TurnOn,
                        ));
                    }
                    tokio::time::sleep(Duration::from_millis(240)).await;
                }
            }
        }
    });
    task_t_reader.await?;
    task_t_writer.await?;
    task_mqtt_reader.await?;
    task_mqtt_writer.await?;
    Ok(())
}
use mqtt_endpoint_tokio::mqtt_ep;
use mqtt_endpoint_tokio::mqtt_ep::Mode;
use mqtt_endpoint_tokio::mqtt_ep::packet::v5_0::Connect;
use mqtt_endpoint_tokio::mqtt_ep::role;
use mqtt_endpoint_tokio::mqtt_ep::transport::TcpTransport;

async fn mqtt_hello() -> Result<(), Box<dyn std::error::Error>> {
    // Create endpoint
    println!("Hello MQTT");
    let endpoint: mqtt_ep::GenericEndpoint<role::Client, u16> =
        mqtt_ep::endpoint::Endpoint::new(mqtt_ep::Version::V5_0);

    // Connect to broker
    let tcp_stream =
        mqtt_ep::transport::connect_helper::connect_tcp("127.0.0.1:1883", None).await?;
    let transport = mqtt_ep::transport::TcpTransport::from_stream(tcp_stream);
    endpoint
        .attach(transport, mqtt_ep::endpoint::Mode::Client)
        .await?;

    // Send CONNECT packet
    let connect = mqtt_ep::packet::v5_0::Connect::builder()
        .client_id("rust-client")?
        .keep_alive(60)
        .clean_start(true)
        .build()?;

    // Send through connection (returns events to handle)
    endpoint.send(connect).await?;

    // handle_events(&mut stream, &mut connection, events)?;

    // // Publish a message
    // let publish_packet = mqtt::packet::v5_0::Publish::builder()
    //     .topic_name("test/topic")
    //     .unwrap()
    //     .qos(mqtt::packet::Qos::AtLeastOnce)
    //     .payload(b"Hello, MQTT!")
    //     .packet_id(connection.acquire_packet_id()?)
    //     .build()?;

    // let events = connection.checked_send(publish_packet);
    // handle_events(&mut stream, &mut connection, events)?;

    // Receive CONNACK

    let packet = endpoint.recv().await?;
    println!("Received: {packet:?}");

    Ok(())
}

async fn mqtt_read_task() {}
async fn mqtt_write_task() {}

async fn from_telldus(
    mut reader: BufReader<Box<dyn SerialPort>>,
    tx: mpsc::Sender<usize>,
) -> Result<(), Box<dyn std::error::Error>> {
    loop {
        let mut buffer = Vec::new();
        reader.read_until(b'\n', &mut buffer)?;
        let len = buffer.len();
        if len >= 4 {
            let line = String::from_utf8_lossy(&buffer[2..len - 2]);
            let full = String::from_utf8_lossy(&buffer[0..len - 2]);
            let t = telldus::parse_me(&line);
            println!("{full:?} {:?}", t);
        }
    }
}
