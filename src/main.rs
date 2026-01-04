fn main() {
    println!("Hello, world!");
}

use serde::Deserialize;
use serde_keyvalue::from_key_values;

#[derive(Debug, PartialEq, Deserialize)]
enum Model {
    codeswitch,
}

#[derive(Debug, PartialEq, Deserialize)]
enum Protcol {
    oregon,
    arctech,
}
#[derive(Debug, PartialEq, Deserialize)]
struct TelldusCommand {
    #[serde(deserialize_with = "de_hex_u64")]
    data: u64,
    model: Model,
    protocol: Protcol,
}

#[derive(Debug, PartialEq)]

enum Telldus {
    Nexa(u16),
    Oregon(OregonReading),
}

impl From<TelldusCommand> for Telldus {
    fn from(value: TelldusCommand) -> Self {
        match value {
            TelldusCommand {
                data,
                model,
                protocol: Protcol::arctech,
            } => Telldus::Nexa(data as u16),
            TelldusCommand {
                data,
                model,
                protocol: Protcol::oregon,
            } => Telldus::Oregon(decode_oregon(data)),
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct OregonReading {
    pub sensor_id: u16,
    pub channel: u8,
    pub battery_low: bool,
    pub temperature_c: f32,
    pub humidity: u8,
}

fn decode_oregon(data_hex: u64) -> OregonReading {
    let b: [u8; 8] = data_hex.to_le_bytes();

    let sensor_id = u16::from_le_bytes([b[1], b[2]]);

    let channel = (b[3] >> 4) & 0x03;
    let battery_low = (b[3] & 0x04) != 0;

    // Temperature (BCD)
    let temp_lsb = b[4];
    let temp_msb = b[5];

    let temp = ((temp_lsb & 0x0F) as f32)
        + ((temp_lsb >> 4) as f32 * 10.0)
        + ((temp_msb & 0x0F) as f32 * 100.0);

    let temperature_c = if (temp_msb & 0x08) != 0 {
        -temp / 10.0
    } else {
        temp / 10.0
    };

    // Humidity (if present)
    let humidity = ((b[6] >> 4) * 10 + (b[6] & 0x0F)) as u8;

    OregonReading {
        sensor_id,
        channel,
        battery_low,
        temperature_c,
        humidity,
    }
}

fn parse_me(data: &str) -> Option<Telldus> {
    let work: Result<TelldusCommand, serde_keyvalue::ParseError> =
        serde_keyvalue::from_key_values(data);
    println!("Denig{work:?}");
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
    let data = b"+Wprotocol:arctech;model:codeswitch;data:0xE00;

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

    let x = parse_me(&data);
    assert_eq!(x, Some(Telldus::Nexa(0xE10)));
}
