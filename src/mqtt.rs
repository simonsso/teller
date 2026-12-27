use crate::{nexa, telldus::Telldus, telldus_phy};
use mqtt_endpoint_tokio::mqtt_ep;
use mqtt_endpoint_tokio::mqtt_ep::role;
use std::str::FromStr;
use tokio::sync::mpsc;

#[derive(Clone, PartialEq, Eq)]
pub struct MqttCredentials {
    username: String,
    password: String,
}

impl FromStr for MqttCredentials {
    type Err = &'static str;

    fn from_str(credentials: &str) -> Result<Self, Self::Err> {
        let Some((username, password)) = credentials.split_once(':') else {
            return Err("MQTTCREDENTIALS must use the user:password format");
        };
        if username.is_empty() {
            return Err("MQTTCREDENTIALS username must not be empty");
        }
        Ok(Self {
            username: username.to_owned(),
            password: password.to_owned(),
        })
    }
}

impl std::fmt::Debug for MqttCredentials {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("MqttCredentials")
            .field("username", &self.username)
            .field("password", &"[REDACTED]")
            .finish()
    }
}

#[derive(Default)]
pub struct Config {
    verbose: bool,
    broker: String,
    nexa_repeat: u32,
    credentials: Option<MqttCredentials>,
}

impl From<crate::commands::Config> for Config {
    fn from(config: crate::commands::Config) -> Self {
        Config {
            verbose: config.verbose,
            broker: config.mqtt_broker,
            nexa_repeat: config.nexa_repeat,
            credentials: config.mqtt_credentials,
        }
    }
}

pub async fn run(
    mut rx: mpsc::Receiver<Telldus>,
    writer: telldus_phy::Writer,
    config: Config,
) -> Result<(), Box<dyn std::error::Error>> {
    let endpoint: mqtt_ep::GenericEndpoint<role::Client, u16> =
        mqtt_ep::endpoint::Endpoint::new(mqtt_ep::Version::V5_0);

    let tcp_stream = mqtt_ep::transport::connect_helper::connect_tcp(&config.broker, None).await?;
    let transport = mqtt_ep::transport::TcpTransport::from_stream(tcp_stream);
    endpoint
        .attach(transport, mqtt_ep::endpoint::Mode::Client)
        .await?;

    let connect_builder = mqtt_ep::packet::v5_0::Connect::builder()
        .client_id("teller")?
        .keep_alive(60)
        .clean_start(true);
    let connect = if let Some(credentials) = &config.credentials {
        connect_builder
            .user_name(&credentials.username)?
            .password(credentials.password.as_bytes().to_vec())?
    } else {
        connect_builder
    }
    .build()?;

    endpoint.send(connect).await?;

    match endpoint.recv().await? {
        mqtt_ep::packet::GenericPacket::V5_0Connack(connack)
            if connack.reason_code() == mqtt_ep::result_code::ConnectReasonCode::Success => {}
        packet => return Err(format!("MQTT connection was not accepted: {packet:?}").into()),
    }

    let packet_id = endpoint.acquire_packet_id().await?;
    let sub_opts = mqtt_ep::packet::SubOpts::new().set_qos(mqtt_ep::packet::Qos::AtMostOnce);
    let subscriptions = [mqtt_ep::packet::SubEntry::new("nexa/+", sub_opts)?];
    let subscribe = mqtt_ep::packet::v5_0::Subscribe::builder()
        .packet_id(packet_id)
        .entries(subscriptions)
        .build()?;
    endpoint.send(subscribe).await?;

    match endpoint.recv().await? {
        mqtt_ep::packet::GenericPacket::V5_0Suback(_) => {}
        packet => return Err(format!("Expected MQTT SUBACK, received: {packet:?}").into()),
    }

    // Keep the receive request alive when the Telldus channel wins select.
    let mut mqtt_recv = Box::pin(endpoint.recv());
    loop {
        tokio::select! {
            Some(message) = rx.recv() => {
                if config.verbose{ println!("{message:?}")};
                for (topic, payload) in telldus_mqtt_messages(&message) {
                    let publish = mqtt_ep::packet::v5_0::Publish::builder()
                        .topic_name(topic)?
                        .payload(payload.as_bytes())
                        .build()?;
                    endpoint.send(publish).await?;
                }
            }
            packet = &mut mqtt_recv => {
                let packet = packet?;
                mqtt_recv.as_mut().set(endpoint.recv());
                if let mqtt_ep::packet::GenericPacket::V5_0Publish(publish) = packet {
                    if let Some((code, switch)) =
                        nexa_command_from_topic(publish.topic_name(), publish.payload().as_slice())
                    {
                        for _ in 0..config.nexa_repeat {
                            telldus_phy::write_nexa(&writer, code, switch).await?;
                            let _ = tokio::time::sleep(std::time::Duration::from_millis(50)).await;
                        }
                    }
                }
            }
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

fn nexa_command_from_topic(
    topic: &str,
    payload: &[u8],
) -> Option<(nexa::NexaCode, nexa::NexaSwitch)> {
    let mut parts = topic.split('/');
    let (Some("nexa"), Some(code), None) = (parts.next(), parts.next(), parts.next()) else {
        return None;
    };
    let code = code.parse().ok()?;
    let switch = match payload {
        b"On" | b"ON" | b"on" => nexa::NexaSwitch::TurnOn,
        b"Off" | b"OFF" | b"off" => nexa::NexaSwitch::TurnOff,
        _ => return None,
    };
    Some((code, switch))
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
            nexa_command_from_topic("nexa/A1", b"Off"),
            Some(("A1".parse().unwrap(), nexa::NexaSwitch::TurnOff))
        );
        assert_eq!(nexa_command_from_topic("nexa/A17", b"On"), None);
        assert_eq!(nexa_command_from_topic("nexa/A1/On", b"On"), None);
        assert_eq!(nexa_command_from_topic("nexa/A1", b"invalid"), None);
    }

    #[test]
    fn parses_mqtt_credentials_with_colons_in_password() {
        assert_eq!(
            "user:pass:word".parse::<MqttCredentials>(),
            Ok(MqttCredentials {
                username: "user".to_owned(),
                password: "pass:word".to_owned()
            })
        );
        assert_eq!(
            format!("{:?}", "user:secret".parse::<MqttCredentials>().unwrap()),
            "MqttCredentials { username: \"user\", password: \"[REDACTED]\" }"
        );
    }

    #[test]
    fn rejects_mqtt_credentials_without_username_or_separator() {
        assert!("password".parse::<MqttCredentials>().is_err());
        assert!(":password".parse::<MqttCredentials>().is_err());
    }
}
