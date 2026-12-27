mod commands;
mod mqtt;
mod nexa;
mod telldus;
mod telldus_phy;

use clap::Parser;
use std::sync::Arc;
use std::time::Duration;
use tokio::{sync::mpsc, task};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = commands::Config::parse();

    let (tx, rx) = mpsc::channel::<telldus::Telldus>(100);

    let (reader, writer) =
        telldus_phy::open("/dev/tellstickDuo", 9600, Duration::from_secs_f32(3600.0))?;

    let nexa = match (config.nexaon, config.nexaoff) {
        (Some(code), None) => Some((code, nexa::NexaSwitch::TurnOn)),
        (None, Some(code)) => Some((code, nexa::NexaSwitch::TurnOff)),
        (Some(_), Some(_)) => {
            eprintln!("Cannot specify both --nexaon and --nexaoff");
            return Ok(());
        }
        (None, None) => None,
    };

    if let Some((code, switch)) = nexa {
        for _ in 0..config.nexa_repeat {
            telldus_phy::write_nexa(&writer, code, switch).await?;
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        return Ok(());
    }

    let task_t_reader = task::spawn(async move {
        if let Err(error) = telldus_phy::read_telldus(reader, tx).await {
            eprintln!("Serial read failed: {error}");
        }
    });

    let mqtt_writer = Arc::clone(&writer);

    let task_t_writer = task::spawn(async move {
        if config.wardial {
            let mut index: u8 = 255;
            loop {
                index = index.wrapping_add(1);
                for switch in [nexa::NexaSwitch::TurnOff, nexa::NexaSwitch::TurnOn] {
                    if let Err(error) =
                        telldus_phy::write_nexa(&writer, nexa::NexaCode::from(index), switch).await
                    {
                        eprintln!("Failed to transmit Nexa command: {error}");
                        return;
                    }
                    let delay = match switch {
                        nexa::NexaSwitch::TurnOff => 1260,
                        nexa::NexaSwitch::TurnOn => 240,
                    };
                    tokio::time::sleep(Duration::from_millis(delay)).await;
                }
            }
        }
    });

    let task_mqtt_reader = task::spawn(async move {
        mqtt::run(rx, mqtt_writer, config.into())
            .await
            .map_err(|error| std::io::Error::other(format!("MQTT task failed: {error}")))
    });
    task_mqtt_reader.await??;
    task_t_reader.await?;
    task_t_writer.await?;
    Ok(())
}
