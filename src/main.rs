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
    let mut mqtt_config = mqtt::Config::new()
        .with_verbose(config.verbose)
        .with_broker(config.mqtt_broker);
    if let Some(credentials) = config.mqtt_credentials {
        mqtt_config = mqtt_config.with_credentials(credentials);
    }

    let (tx, rx) = mpsc::channel::<telldus::Telldus>(100);

    if config.dump {
        nexa::dump_tests();
    }

    let (reader, writer) =
        telldus_phy::open("/dev/tellstickDuo", 9600, Duration::from_secs_f32(3600.0))?;

    if let Some(code) = config.nexaoff {
        telldus_phy::write_nexa(&writer, code, nexa::NexaSwitch::TurnOff).await?;
        return Ok(());
    }
    if let Some(code) = config.nexaon {
        telldus_phy::write_nexa(&writer, code, nexa::NexaSwitch::TurnOn).await?;
        return Ok(());
    }

    let task_t_reader = task::spawn(async move {
        if let Err(error) = telldus_phy::read_telldus(reader, tx).await {
            eprintln!("Serial read failed: {error}");
        }
    });

    let mqtt_writer = Arc::clone(&writer);
    let task_mqtt_reader = task::spawn(async move {
        mqtt::run(rx, mqtt_writer, mqtt_config)
            .await
            .map_err(|error| std::io::Error::other(format!("MQTT task failed: {error}")))
    });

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

    task_mqtt_reader.await??;
    task_t_reader.await?;
    task_t_writer.await?;
    Ok(())
}
