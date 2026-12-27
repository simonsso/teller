use crate::mqtt::MqttCredentials;
use crate::nexa::NexaCode;
use clap::Parser;
#[derive(Parser, Debug)]
#[clap(author, version, about)]
pub struct Config {
    /// Verbose log level Info -> Debug
    #[clap(short = 'v', long, value_parser)]
    pub verbose: bool,
    #[clap(long)]
    pub wardial: bool,
    #[clap(long)]
    pub nexaon: Option<NexaCode>,
    #[clap(long)]
    pub nexaoff: Option<NexaCode>,
    #[clap(long, env = "MQTTBROKER", default_value = "127.0.0.1:1883")]
    pub mqtt_broker: String,
    #[clap(long, env = "MQTTCREDENTIALS")]
    pub mqtt_credentials: Option<MqttCredentials>,
    #[clap(long, env = "TELLER_NEXA_REPEAT", default_value = "3")]
    pub nexa_repeat: u32,
}
