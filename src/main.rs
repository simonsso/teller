fn main() {
    println!("Hello, world!");
}

use serde_keyvalue::from_key_values;
use serde::Deserialize;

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
struct TelldusCommand{
    data: String,
    model: Model,
    protocol: Protcol,
}

#[derive(Debug, PartialEq, Deserialize)]

enum Telldus {
    Nexa(u16),
    Oregon(f32,u8),
}


impl From<TelldusCommand> for Telldus{
    fn from(value: TelldusCommand) -> Self {
        match value {
            TelldusCommand { data, model, protocol : Protcol::arctech  } => {
                Telldus::Nexa(0 as u16)
            },
            TelldusCommand { data, model, protocol : Protcol::oregon  } => {
                Telldus::Oregon(0.9, 0)
            },
        }
    }
}

fn parse_me(data:&str) -> Option<Telldus>{
    let work: Result<TelldusCommand, serde_keyvalue::ParseError> = serde_keyvalue::from_key_values(data);
    println!("Denig{work:?}");
    work.ok().map(|x|x.into())
}


fn de_hex_u64<'de, D>(deserializer: D) -> Result<u64, D::Error>
where
    D: Deserializer<'de>,
{
    let s: &str = Deserialize::deserialize(deserializer)?;

    let s = s.strip_prefix("0x").unwrap_or(s);
    u64::from_str_radix(s, 16).map_err(de::Error::custom)
}

#[test]

fn test_data_stream(){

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
fn test_nexa_line(){
    let data = "protocol=arctech,model=codeswitch,data=0xE10,";

    let x = parse_me(&data);
    assert_eq!(x, Some(Telldus::Nexa(0xE10)));

}