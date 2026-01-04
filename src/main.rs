fn main() {
    println!("Hello, world!");
}

use serde::Deserialize;
use serde_keyvalue::from_key_values;
use serde_keyvalue_prim as serde_keyvalue;

#[derive(Debug, PartialEq, Deserialize)]
enum Model {
    codeswitch,
    #[serde(rename = "0x1A2D")]
    oregon_1A2D,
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
    None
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
                model: Model::oregon_1A2D,
                protocol: Protcol::oregon,
            } => Telldus::Oregon(decode_oregon(data)),
            _ => Telldus::None,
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
    // Follow ProtocolOregon::decode1A2D logic but operate on bytes directly
    let b: [u8; 8] = data_hex.to_be_bytes();

    assert!(b[0] == 0x40); // Oregon sensor data prefix

    // According to the C++ algorithm: the last byte is checksum2 (unused),
    // the previous byte is checksum1. We compute a checksum by summing
    // nibbles from the intermediate bytes in the same order.
    let checksum1 = b[6];
    let mut checksum: u8 = 0;

    // byte 5 -> hum1 (low nibble), add both nibbles
    let b5 = b[5];
    checksum = checksum.wrapping_add(((b5 >> 4) & 0xF) + (b5 & 0xF));
    let hum1 = b5 & 0xF;

    // byte 4 -> neg flag is bit 3, hum2 is high nibble
    let b4 = b[4];
    checksum = checksum.wrapping_add(((b4 >> 4) & 0xF) + (b4 & 0xF));
    let neg = (b4 & (1 << 3)) != 0;
    let hum2 = (b4 >> 4) & 0xF;

    // byte 3 -> temp2 (low nibble), temp1 (high nibble)
    let b3 = b[3];
    checksum = checksum.wrapping_add(((b3 >> 4) & 0xF) + (b3 & 0xF));
    let temp2 = b3 & 0xF;
    let temp1 = (b3 >> 4) & 0xF;

    // byte 2 -> temp3 is high nibble
    let b2 = b[2];
    checksum = checksum.wrapping_add(((b2 >> 4) & 0xF) + (b2 & 0xF));
    let temp3 = (b2 >> 4) & 0xF;

    // byte 1 -> address (sensor id low byte)
    let b1 = b[1];
    checksum = checksum.wrapping_add(((b1 >> 4) & 0xF) + (b1 & 0xF));
    let address = b1;

    // byte 0 -> add its nibbles too (channel / family)
    let b0 = b[0];
    checksum = checksum.wrapping_add(((b0 >> 4) & 0xF) + (b0 & 0xF));

    // Add constant used in C++ checksum adjustments
    checksum = checksum.wrapping_add(0x1 + 0xA + 0x2 + 0xD - 0xA);

    assert!(checksum == checksum1);

    // Build fields similar to the C++ output
    let temperature = ((temp1 as i32 * 100) + (temp2 as i32 * 10) + (temp3 as i32)) as f32 / 10.0;
    let temperature_c = if neg { -temperature } else { temperature };
    let humidity = (hum1 as u8) * 10 + (hum2 as u8);

    // Map channel and battery similar to previous logic where possible
    let channel = (b3 >> 4) & 0x03;
    let battery_low = (b3 & 0x04) != 0;

    OregonReading {
        sensor_id: address as u16,
        channel,
        battery_low,
        temperature_c,
        humidity,
    }
}

fn parse_me(data: &str) -> Option<Telldus> {
    let work: Result<TelldusCommand, serde_keyvalue::ParseError> =
        serde_keyvalue::from_key_values(data);
    // println!("Decoding {work:?}");
    // if let Ok(w) = &work {
    //    println!("Parsed as {:x}",w.data);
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

#[test]
fn test_oregon_line() {
    let data = "class:sensor;protocol:oregon;model:0x1A2D;data:40F9621750834CB4";

    let x = parse_me(&data);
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
    let data = "class:sensor;protocol:oregon;model:0x1A2D;data:404988238044462E";
    let x = parse_me(&data);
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
