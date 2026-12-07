use crate::nexa::{NexaCode, NexaSwitch};
use serde::Deserialize;
use serde_keyvalue_prim as serde_keyvalue;

#[derive(Debug, PartialEq, Deserialize)]
enum Model {
    #[serde(rename = "codeswitch")]
    Codeswitch,
    #[serde(rename = "0x1A2D")]
    Oregon1a2d,
}

#[derive(Debug, PartialEq, Deserialize)]
enum Protocol {
    #[serde(rename = "oregon")]
    Oregon,
    #[serde(rename = "arctech")]
    ArcTech,
}
#[derive(Debug, PartialEq, Deserialize)]
struct TelldusCommand {
    #[serde(deserialize_with = "de_hex_u64")]
    data: u64,
    model: Model,
    protocol: Protocol,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Telldus {
    Nexa(NexaCode, NexaSwitch),
    Oregon(OregonReading),
    None,
}

impl From<TelldusCommand> for Telldus {
    fn from(value: TelldusCommand) -> Self {
        match value {
            TelldusCommand {
                data,
                model: _model,
                protocol: Protocol::ArcTech,
            } => {
                let code = ((data as u8 & 0x0F) << 4) | ((data as u8 & 0xF0) >> 4);
                match data & 0xF00 {
                    0xe00 => Telldus::Nexa(NexaCode::new(code), NexaSwitch::TurnOn),
                    0x600 => Telldus::Nexa(NexaCode::new(code), NexaSwitch::TurnOff),
                    _ => Telldus::None,
                }
            }
            TelldusCommand {
                data,
                model: Model::Oregon1a2d,
                protocol: Protocol::Oregon,
            } => decode_oregon(data).map_or(Telldus::None, Telldus::Oregon),
            _ => Telldus::None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct OregonReading {
    pub sensor_id: u8,
    pub channel: u8,
    pub battery_low: bool,
    pub temperature_c: f32,
    pub humidity: u8,
}

fn decode_oregon(data_hex: u64) -> Option<OregonReading> {
    // calculate the sum of nibbles for byte 0-5
    let checksum = ((data_hex & 0xF0F0_F0F0_F0F0_0000) >> 4) + (data_hex & 0x0F0F_0F0F_0F0F_0000);
    let checksum = ((checksum & 0x1F00_1F00_1F00_0000) >> 8) + (checksum & 0x001F_001F_001F_0000);
    let checksum = ((checksum & 0xFFFF_0000_FFFF_0000) >> 16) + (checksum & 0x0000FFFF_0000FFFF);
    let checksum = ((checksum & 0xFFFF_FFFF_0000_0000) >> 32) + (checksum & 0xFFFFFFFF) + 16;
    let checksum = (checksum & 0xFF) as u8;

    let b: [u8; 8] = data_hex.to_be_bytes();

    // TODO: consider Result return type
    if b[0] != 0x40 {
        return None;
    }; // Oregon sensor data prefix
    if checksum != b[6] {
        return None;
    };

    // Humidity nibbles // SIC! why is this split over two bytes?
    let hum_upper = b[5] & 0xF;
    let hum_lower = (b[4] >> 4) & 0xF;
    let humidity = hum_upper * 10 + hum_lower;

    // Temperature
    let negative_temperature = (b[4] & 8) != 0;
    let temp_10 = (b[3] >> 4) & 0xF;
    let temp_1 = b[3] & 0xF;
    let temp_decimal = (b[2] >> 4) & 0xF;
    let temperature =
        ((temp_10 as i32 * 100) + (temp_1 as i32 * 10) + (temp_decimal as i32)) as f32 / 10.0;
    let temperature_c = if negative_temperature {
        -temperature
    } else {
        temperature
    };

    let sensor_id = b[1];

    // Channel and battery bits
    let channel = (b[3] >> 4) & 0x03;
    let battery_low = (b[3] & 0x04) != 0;

    Some(OregonReading {
        sensor_id,
        channel,
        battery_low,
        temperature_c,
        humidity,
    })
}

pub fn parse_me(data: &str) -> Option<Telldus> {
    let work: Result<TelldusCommand, serde_keyvalue::ParseError> =
        serde_keyvalue::from_key_values(data);
    // println!("Decoding {work:?}");
    // if let Ok(w) = &work {
    //     println!("Parsed as {:x}", w.data);
    // }
    work.ok().map(|x| x.into())
}

fn de_hex_u64<'de, D>(deserializer: D) -> Result<u64, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let s = String::deserialize(deserializer)?;

    let s = s.strip_prefix("0x").unwrap_or(&s);
    u64::from_str_radix(s, 16).map_err(serde::de::Error::custom)
}

#[test]

fn test_data_stream() {
    let _data = b"+Wprotocol:arctech;model:codeswitch;data:0xE00;

Unknown command (0)

+Wprotocol:arctech;model:codeswitch;data:0xE00;

+Wprotocol:arctech;model:codeswitch;data:0xE00;

Unknown command (99)

+Wprotocol:arctech;model:codeswitch;data:0xE00;

Unknown command (99)

+Wprotocol:arctech;model:codeswitch;data:0xE00;

+Wprotocol:arctech;model:codeswitch;data:0xE00;

Unknown command (116)

Unknown command (99)

Unknown command (114)

+Wprotocol:arctech;model:codeswitch;data:0x600;

Unknown command (0)

+Wprotocol:arctech;model:codeswitch;data:0x600;

+Wprotocol:arctech;model:codeswitch;data:0x600;

Unknown command (111)

+Wprotocol:arctech;model:codeswitch;data:0x600;

Unknown command (116)

+Wprotocol:arctech;model:codeswitch;data:0x600;

+Wprotocol:arctech;model:codeswitch;data:0x600;

Unknown command (111)

Unknown command (99)

Unknown command (114)

+Wprotocol:arctech;model:codeswitch;data:0xE00;

Unknown command (0)

+Wprotocol:arctech;model:codeswitch;data:0xE00;

+Wprotocol:arctech;model:codeswitch;data:0xE00;

Unknown command (111)

+Wprotocol:arctech;model:codeswitch;data:0xE00;

Unknown command (99)

+Wprotocol:arctech;model:codeswitch;data:0xE00;

+Wprotocol:arctech;model:codeswitch;data:0xE00;

Unknown command (116)

Unknown command (101)

Unknown command (114)

+Wprotocol:arctech;model:codeswitch;data:0xE10;

Unknown command (0)

+Wprotocol:arctech;model:codeswitch;data:0xE10;

+Wprotocol:arctech;model:codeswitch;data:0xE10;

Unknown command (58)

+Wprotocol:arctech;model:codeswitch;data:0xE10;

Unknown command (99)

+Wprotocol:arctech;model:codeswitch;data:0xE10;

Unknown command (116)

Unknown command (114)

+Wprotocol:arctech;model:codeswitch;data:0x610;

Unknown command (114)

+Wprotocol:arctech;model:codeswitch;data:0x610;

+Wprotocol:arctech;model:codeswitch;data:0x610;

Unknown command (111)

+Wprotocol:arctech;model:codeswitch;data:0x610;

Unknown command (114)

+Wprotocol:arctech;model:codeswitch;data:0x610;

+Wprotocol:arctech;model:codeswitch;data:0x610;

Unknown command (111)

Unknown command (116)

Unknown command (114)

+Wprotocol:arctech;model:codeswitch;data:0xE20;

Unknown command (114)

+Wprotocol:arctech;model:codeswitch;data:0xE20;

+Wprotocol:arctech;model:codeswitch;data:0xE20;

Unknown command (97)

+Wprotocol:arctech;model:codeswitch;data:0xE20;

Unknown command (97)

+Wprotocol:arctech;model:codeswitch;data:0xE20;

+Wprotocol:arctech;model:codeswitch;data:0xE20;

Unknown command (111)

+Wprotocol:arctech;model:codeswitch;data:0xE20;

Unknown command (99)

Unknown command (114)

Unknown command (114)

+Wprotocol:arctech;model:codeswitch;data:0xE10;

Unknown command (114)

+Wprotocol:arctech;model:codeswitch;data:0xE10;

+Wprotocol:arctech;model:codeswitch;data:0xE10;

Unknown command (58)

+Wprotocol:arctech;model:codeswitch;data:0xE10;

Unknown command (97)

+Wprotocol:arctech;model:codeswitch;data:0xE10;

+Wprotocol:arctech;model:codeswitch;data:0xE10;

Unknown command (114)

+Wprotocol:arctech;model:codeswitch;data:0xE10;

Unknown command (101)

Unknown command (114)

Unknown command (114)

+Wprotocol:arctech;model:codeswitch;data:0xE00;

Unknown command (114)

+Wprotocol:arctech;model:codeswitch;data:0xE00;

+Wprotocol:arctech;model:codeswitch;data:0xE00;

+Wprotocol:arctech;model:codeswitch;data:0xE00;

Unknown command (112)

+Wprotocol:arctech;model:codeswitch;data:0xE00;

Unknown command (99)

+Wprotocol:arctech;model:codeswitch;data:0xE00;

Unknown command (100)

Unknown command (111)

Unknown command (114)

+Wclass:sensor;protocol:oregon;model:0x1A2D;data:40BB722100443EE8;

Unknown command (0)

+Wclass:sensor;protocol:oregon;model:0x1A2D;data:40BB722100443EE8;

Unknown command (108)

+Wclass:sensor;protocol:oregon;model:0x1A2D;data:40BB1223604440A1;

Unknown command (0)

+Wclass:sensor;protocol:oregon;model:0x1A2D;data:40BB1223604440A1;

Unknown command (108)

+Wclass:sensor;protocol:oregon;model:0x1A2D;data:404988238044462E;

Unknown command (0)

+Wclass:sensor;protocol:oregon;model:0x1A2D;data:404988238044462E;

Unknown command (59)

+Wclass:sensor;protocol:oregon;model:0x1A2D;data:40F9282480444CD5;

Unknown command (0)

+Wclass:sensor;protocol:oregon;model:0x1A2D;data:40F9282480444CD5;

";
}

#[test]
fn test_nexa_line() {
    let data = "protocol=arctech,model=codeswitch,data=0xE10,";

    let x = parse_me(data);
    assert_eq!(
        x,
        Some(Telldus::Nexa(NexaCode::new(0x01), NexaSwitch::TurnOn))
    );
}

#[test]
fn test_oregon_line() {
    let data = "class:sensor;protocol:oregon;model:0x1A2D;data:40F9621750834CB4";

    let x = parse_me(data);
    assert_eq!(
        x,
        Some(Telldus::Oregon(OregonReading {
            sensor_id: 249,
            channel: 1,
            battery_low: true,
            temperature_c: 17.6,
            humidity: 35
        }))
    );
    let data = "class:sensor;protocol:oregon;model:0x1A2D;data:404988238044462E;";
    let x = parse_me(data);
    assert_eq!(
        x,
        Some(Telldus::Oregon(OregonReading {
            sensor_id: 73,
            channel: 2,
            battery_low: false,
            temperature_c: 23.8,
            humidity: 48
        }))
    );
}
