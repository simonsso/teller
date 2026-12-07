mod telldus;

use clap::Parser;
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, ReadHalf, WriteHalf};
use tokio::task;
use tokio_serial::SerialStream;

mod commands;

mod nexa;
use tokio::sync::{mpsc, Mutex};

type SerialWriter = Arc<Mutex<WriteHalf<SerialStream>>>;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = commands::Config::parse();

    let (tx, rx) = mpsc::channel::<Telldus>(100);

    if config.dump {
        nexa::dump_tests();
    }

    let serial =
        tokio_serial::new("/dev/tellstickDuo", 9600).timeout(Duration::from_secs_f32(3600.0));
    let port = SerialStream::open(&serial).expect("Failed to open port");
    let (reader, writer) = tokio::io::split(port);
    let writer = Arc::new(Mutex::new(writer));

    // One shot.
    if let Some(index) = config.nexaoff {
        write_nexa(&writer, index, nexa::NexaSwitch::TurnOff).await?;
        return Ok(());
    }
    if let Some(index) = config.nexaon {
        write_nexa(&writer, index, nexa::NexaSwitch::TurnOn).await?;
        return Ok(());
    }
    let reader = BufReader::new(reader);
    let mqtt_writer = Arc::clone(&writer);

    let task_t_reader = task::spawn(async move {
        let ans = from_telldus(reader, tx).await;
        if let Err(e) = ans {
            println!("Error {e:?}");
        }
    });

    let task_mqtt_reader = task::spawn(async move {
        let e = mqtt_hello(rx, mqtt_writer).await;
        println!("Hello Error: {e:?}")
    });

    let task_t_writer = task::spawn(async move {
        let mut i: u8 = 255;
        if config.wardial {
            loop {
                {
                    i = i.wrapping_add(1);
                    {
                    if let Err(error) = write_nexa(
                        &writer,
                            nexa::NexaCode::from(i),
                            nexa::NexaSwitch::TurnOff,
                    )
                    .await
                    {
                        eprintln!("Failed to transmit Nexa command: {error}");
                        return;
                    }
                        tokio::time::sleep(Duration::from_millis(1260)).await;
                    if let Err(error) = write_nexa(
                        &writer,
                            nexa::NexaCode::from(i),
                            nexa::NexaSwitch::TurnOn,
                    )
                    .await
                    {
                        eprintln!("Failed to transmit Nexa command: {error}");
                        return;
                    }
                    }
                    tokio::time::sleep(Duration::from_millis(240)).await;
                }
            }
        }
    });
    task_t_reader.await?;
    task_t_writer.await?;
    task_mqtt_reader.await?;
    Ok(())
}
use mqtt_endpoint_tokio::mqtt_ep;
use mqtt_endpoint_tokio::mqtt_ep::role;

use crate::telldus::Telldus;

async fn mqtt_hello(
    mut rx: mpsc::Receiver<Telldus>,
    writer: SerialWriter,
) -> Result<(), Box<dyn std::error::Error>> {
    let endpoint: mqtt_ep::GenericEndpoint<role::Client, u16> =
        mqtt_ep::endpoint::Endpoint::new(mqtt_ep::Version::V5_0);

    let tcp_stream =
        mqtt_ep::transport::connect_helper::connect_tcp("127.0.0.1:1883", None).await?;
    let transport = mqtt_ep::transport::TcpTransport::from_stream(tcp_stream);
    endpoint
        .attach(transport, mqtt_ep::endpoint::Mode::Client)
        .await?;

    // Send CONNECT packet
    let connect = mqtt_ep::packet::v5_0::Connect::builder()
        .client_id("teller")?
        .keep_alive(60)
        .clean_start(true)
        .build()?;

    endpoint.send(connect).await?;

    match endpoint.recv().await? {
        mqtt_ep::packet::GenericPacket::V5_0Connack(connack)
            if connack.reason_code() == mqtt_ep::result_code::ConnectReasonCode::Success => {}
        packet => {
            return Err(format!("MQTT connection was not accepted: {packet:?}").into());
        }
    }

    let packet_id = endpoint.acquire_packet_id().await?;
    let sub_opts = mqtt_ep::packet::SubOpts::new().set_qos(mqtt_ep::packet::Qos::AtMostOnce);
    let subscriptions = [
        mqtt_ep::packet::SubEntry::new("nexa/+/TurnOn", sub_opts)?,
        mqtt_ep::packet::SubEntry::new("nexa/+/TurnOff", sub_opts)?,
    ];
    let subscribe = mqtt_ep::packet::v5_0::Subscribe::builder()
        .packet_id(packet_id)
        .entries(subscriptions)
        .build()?;
    endpoint.send(subscribe).await?;

    match endpoint.recv().await? {
        mqtt_ep::packet::GenericPacket::V5_0Suback(_) => {}
        packet => return Err(format!("Expected MQTT SUBACK, received: {packet:?}").into()),
    }

    println!("Connected to MQTT broker and subscribed to topics.");
    // Keep this future alive when the Telldus branch wins; endpoint.recv queues a request immediately.
    // let mut mqtt_recv = Box::pin(endpoint.recv());
    loop {
        // tokio::select! {
        println!("Waiting for Telldus messages...");
        while let Some(message) = rx.recv().await {
            println!("Received message from Telldus: {:?}", message);
            for (topic, payload) in telldus_mqtt_messages(&message) {
                let publish = mqtt_ep::packet::v5_0::Publish::builder()
                    .topic_name(topic)?
                    .payload(payload.as_bytes())
                    .build()?;
                endpoint.send(publish).await?;
            }
            //     }
            //     packet = &mut mqtt_recv => {
            //         let packet = packet?;
            //         mqtt_recv.as_mut().set(endpoint.recv());
            //         if let mqtt_ep::packet::GenericPacket::V5_0Publish(publish) = packet {
            //             if let Some((code, switch)) = nexa_command_from_topic(publish.topic_name()) {
            //                 write_nexa(&writer, code, switch).await?;
            //             }
            //         }
            //     }
        }
    }
}

fn telldus_mqtt_messages(message: &Telldus) -> Vec<(String, String)> {
    match message {
        Telldus::Nexa(code, switch) => {
            let state = match switch {
                nexa::NexaSwitch::TurnOn => "On",
                nexa::NexaSwitch::TurnOff => "Off",
            };
            vec![(format!("teller/{code}/{state}"), String::new())]
        }
        Telldus::Oregon(reading) => vec![
            (
                format!(
                    "temperature/{}/{}",
                    reading.sensor_id, reading.temperature_c
                ),
                String::new(),
            ),
            (
                format!("humidity/{}/{}", reading.sensor_id, reading.humidity),
                String::new(),
            ),
        ],
        Telldus::None => Vec::new(),
    }
}

fn nexa_command_from_topic(topic: &str) -> Option<(nexa::NexaCode, nexa::NexaSwitch)> {
    let mut parts = topic.split('/');
    let (Some("nexa"), Some(code), Some(action), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return None;
    };
    let code = code.parse().ok()?;
    let switch = match action {
        "TurnOn" => nexa::NexaSwitch::TurnOn,
        "TurnOff" => nexa::NexaSwitch::TurnOff,
        _ => return None,
    };
    Some((code, switch))
}

async fn write_nexa(
    writer: &SerialWriter,
    code: nexa::NexaCode,
    switch: nexa::NexaSwitch,
) -> std::io::Result<()> {
    writer.lock().await.write_all(&nexa::arc(code, switch)).await
}

async fn from_telldus(
    mut reader: BufReader<ReadHalf<SerialStream>>,
    tx: mpsc::Sender<Telldus>,
) -> Result<(), Box<dyn std::error::Error>> {
    loop {
        let mut buffer = Vec::new();
        reader.read_until(b'\n', &mut buffer).await?;
        let len = buffer.len();
        if len >= 4 {
            let line = String::from_utf8_lossy(&buffer[2..len - 2]);
            if let Some(t) = telldus::parse_me(&line) {
                println!("Parsed Telldus message: {:?}", t);
                let x = tx.send(t).await;
                println!("Sent to MQTT task: {:?}", x);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::telldus::OregonReading;

    #[test]
    fn publishes_nexa_events_on_teller_topics() {
        let messages = telldus_mqtt_messages(&Telldus::Nexa(
            "A4".parse().unwrap(),
            nexa::NexaSwitch::TurnOn,
        ));
        assert_eq!(messages, [("teller/A4/On".into(), String::new())]);
    }

    #[test]
    fn publishes_sensor_values_in_the_topic() {
        let messages = telldus_mqtt_messages(&Telldus::Oregon(OregonReading {
            sensor_id: 73,
            temperature_c: 23.4,
            humidity: 48,
            ..OregonReading::default()
        }));
        assert_eq!(
            messages,
            [
                ("temperature/73/23.4".into(), String::new()),
                ("humidity/73/48".into(), String::new()),
            ]
        );
    }

    #[test]
    fn parses_only_valid_nexa_command_topics() {
        assert_eq!(
            nexa_command_from_topic("nexa/A1/TurnOff"),
            Some(("A1".parse().unwrap(), nexa::NexaSwitch::TurnOff))
        );
        assert_eq!(nexa_command_from_topic("nexa/A17/TurnOn"), None);
        assert_eq!(nexa_command_from_topic("nexa/A1/On"), None);
    }
}
