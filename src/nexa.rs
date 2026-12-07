use std::fmt;
use std::str::FromStr;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NexaSwitch {
    TurnOn,
    TurnOff,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct NexaCode(u8);

impl NexaCode {
    pub fn new(code: u8) -> Self {
        NexaCode(code)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NexaCodeParseError {
    InvalidFormat,
    InvalidHouse,
    InvalidUnit,
}

impl NexaCode {
    pub fn to_u8(self) -> u8 {
        self.0
    }
}

impl From<u8> for NexaCode {
    fn from(code: u8) -> Self {
        NexaCode(code)
    }
}

impl From<NexaCode> for u8 {
    fn from(code: NexaCode) -> Self {
        code.0
    }
}

impl FromStr for NexaCode {
    type Err = NexaCodeParseError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let bytes = value.as_bytes();
        if !(2..=3).contains(&bytes.len()) {
            return Err(NexaCodeParseError::InvalidFormat);
        }

        let house = bytes[0];
        if !(b'A'..=b'P').contains(&house) {
            return Err(NexaCodeParseError::InvalidHouse);
        }

        let unit = std::str::from_utf8(&bytes[1..])
            .ok()
            .and_then(|unit| unit.parse::<u8>().ok())
            .ok_or(NexaCodeParseError::InvalidUnit)?;
        if !(1..=16).contains(&unit) {
            return Err(NexaCodeParseError::InvalidUnit);
        }

        let code = ((house - b'A') << 4) | (unit - 1);
        Ok(NexaCode(code))
    }
}

impl fmt::Display for NexaCode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let code = self.to_u8();
        let house = (b'A' + (code >> 4)) as char;
        let unit = (code & 0x0F) + 1;
        write!(formatter, "{house}{unit}")
    }
}
impl fmt::Debug for NexaCode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let code = self.to_u8();
        let house = (b'A' + (code >> 4)) as char;
        let unit = (code & 0x0F) + 1;
        write!(formatter, "{house}{unit}")
    }
}

impl fmt::Display for NexaCodeParseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            NexaCodeParseError::InvalidFormat => "expected a Nexa code such as A1 or P16",
            NexaCodeParseError::InvalidHouse => "house must be A-P",
            NexaCodeParseError::InvalidUnit => "unit must be 1-16",
        };
        formatter.write_str(message)
    }
}

impl std::error::Error for NexaCodeParseError {}

impl NexaSwitch {
    fn rawcode(&self) -> u8 {
        match self {
            NexaSwitch::TurnOn => 0x0e,
            NexaSwitch::TurnOff => 6,
        }
    }
}
/// arc tech/ nexa protocol index is 4 bits, house code
/// and 4 bits unit code.
pub fn arc(code: NexaCode, switch: NexaSwitch) -> Box<[u8]> {
    fn code_tuple(code: u8) -> Box<[u8]> {
        let mut s: Vec<u8> = Vec::new();
        let mut code = code;
        for _ in 0..4 {
            if (code & 1) == 1 {
                s.extend_from_slice("$kk$".as_bytes());
            } else {
                s.extend_from_slice("$k$k".as_bytes());
            }
            code >>= 1;
        }
        s.into()
    }

    let mut out = Vec::new();

    let code = code.to_u8();
    let int_house = (code & 0xF0) >> 4;
    let index = code & 0xF;

    out.push(b'S');
    out.extend_from_slice(&code_tuple(int_house));
    out.extend_from_slice(&code_tuple(index));
    out.extend_from_slice(&code_tuple(switch.rawcode()));
    out.push(b'$');
    out.push(b'+');
    out.into()
}

pub fn dump_tests() {
    for i in 0..=255 {
        let code = NexaCode::from(i);
        let refval_on = arc(code, NexaSwitch::TurnOn);
        let refval_off = arc(code, NexaSwitch::TurnOff);

        println!("    assert_eq!(fun({i},NexaSwitch::TurnOn),b{refval_on:?});");
        println!("    assert_eq!(fun({i},NexaSwitch::TurnOff),b{refval_off:?});");
    }

    panic!();
}

#[test]
#[rustfmt::skip::attributes(max_width)]

fn test_ex() {
    let fun = arc;
    assert_eq!(
        fun(NexaCode::from(0), NexaSwitch::TurnOn),
        (*b"S$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+").into()
    );
    assert_eq!(
        fun(NexaCode::from(0), NexaSwitch::TurnOff),
        (*b"S$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+").into()
    );
}

#[test]
fn test_nexa_code() {
    let a1: NexaCode = "A1".parse().unwrap();
    assert_eq!(a1.to_u8(), 0);
    assert_eq!(u8::from(a1), 0);
    assert_eq!(a1.to_string(), "A1");

    let a2: NexaCode = "A2".parse().unwrap();
    assert_eq!(a2.to_u8(), 1);

    let b1: NexaCode = "B1".parse().unwrap();
    assert_eq!(b1.to_u8(), 0x10);

    let p16: NexaCode = "P16".parse().unwrap();
    assert_eq!(p16.to_u8(), 0xFF);
    assert_eq!(p16.to_string(), "P16");

    assert_eq!(
        "A0".parse::<NexaCode>(),
        Err(NexaCodeParseError::InvalidUnit)
    );
    assert_eq!(
        "A17".parse::<NexaCode>(),
        Err(NexaCodeParseError::InvalidUnit)
    );
    assert_eq!(
        "Q1".parse::<NexaCode>(),
        Err(NexaCodeParseError::InvalidHouse)
    );
}
#[test]
#[rustfmt::skip]
fn test_all() {
    let fun = arc;
    assert_eq!(fun(NexaCode::from(0),NexaSwitch::TurnOn), (*b"S$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(0),NexaSwitch::TurnOff), (*b"S$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(1),NexaSwitch::TurnOn), (*b"S$k$k$k$k$k$k$k$k$kk$$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(1),NexaSwitch::TurnOff), (*b"S$k$k$k$k$k$k$k$k$kk$$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(2),NexaSwitch::TurnOn), (*b"S$k$k$k$k$k$k$k$k$k$k$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(2),NexaSwitch::TurnOff), (*b"S$k$k$k$k$k$k$k$k$k$k$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(3),NexaSwitch::TurnOn), (*b"S$k$k$k$k$k$k$k$k$kk$$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(3),NexaSwitch::TurnOff), (*b"S$k$k$k$k$k$k$k$k$kk$$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(4),NexaSwitch::TurnOn), (*b"S$k$k$k$k$k$k$k$k$k$k$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(4),NexaSwitch::TurnOff), (*b"S$k$k$k$k$k$k$k$k$k$k$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(5),NexaSwitch::TurnOn), (*b"S$k$k$k$k$k$k$k$k$kk$$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(5),NexaSwitch::TurnOff), (*b"S$k$k$k$k$k$k$k$k$kk$$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(6),NexaSwitch::TurnOn), (*b"S$k$k$k$k$k$k$k$k$k$k$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(6),NexaSwitch::TurnOff), (*b"S$k$k$k$k$k$k$k$k$k$k$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(7),NexaSwitch::TurnOn), (*b"S$k$k$k$k$k$k$k$k$kk$$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(7),NexaSwitch::TurnOff), (*b"S$k$k$k$k$k$k$k$k$kk$$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(8),NexaSwitch::TurnOn), (*b"S$k$k$k$k$k$k$k$k$k$k$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(8),NexaSwitch::TurnOff), (*b"S$k$k$k$k$k$k$k$k$k$k$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(9),NexaSwitch::TurnOn), (*b"S$k$k$k$k$k$k$k$k$kk$$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(9),NexaSwitch::TurnOff), (*b"S$k$k$k$k$k$k$k$k$kk$$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(10),NexaSwitch::TurnOn), (*b"S$k$k$k$k$k$k$k$k$k$k$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(10),NexaSwitch::TurnOff), (*b"S$k$k$k$k$k$k$k$k$k$k$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(11),NexaSwitch::TurnOn), (*b"S$k$k$k$k$k$k$k$k$kk$$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(11),NexaSwitch::TurnOff), (*b"S$k$k$k$k$k$k$k$k$kk$$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(12),NexaSwitch::TurnOn), (*b"S$k$k$k$k$k$k$k$k$k$k$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(12),NexaSwitch::TurnOff), (*b"S$k$k$k$k$k$k$k$k$k$k$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(13),NexaSwitch::TurnOn), (*b"S$k$k$k$k$k$k$k$k$kk$$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(13),NexaSwitch::TurnOff), (*b"S$k$k$k$k$k$k$k$k$kk$$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(14),NexaSwitch::TurnOn), (*b"S$k$k$k$k$k$k$k$k$k$k$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(14),NexaSwitch::TurnOff), (*b"S$k$k$k$k$k$k$k$k$k$k$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(15),NexaSwitch::TurnOn), (*b"S$k$k$k$k$k$k$k$k$kk$$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(15),NexaSwitch::TurnOff), (*b"S$k$k$k$k$k$k$k$k$kk$$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(16),NexaSwitch::TurnOn), (*b"S$kk$$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(16),NexaSwitch::TurnOff), (*b"S$kk$$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(17),NexaSwitch::TurnOn), (*b"S$kk$$k$k$k$k$k$k$kk$$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(17),NexaSwitch::TurnOff), (*b"S$kk$$k$k$k$k$k$k$kk$$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(18),NexaSwitch::TurnOn), (*b"S$kk$$k$k$k$k$k$k$k$k$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(18),NexaSwitch::TurnOff), (*b"S$kk$$k$k$k$k$k$k$k$k$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(19),NexaSwitch::TurnOn), (*b"S$kk$$k$k$k$k$k$k$kk$$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(19),NexaSwitch::TurnOff), (*b"S$kk$$k$k$k$k$k$k$kk$$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(20),NexaSwitch::TurnOn), (*b"S$kk$$k$k$k$k$k$k$k$k$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(20),NexaSwitch::TurnOff), (*b"S$kk$$k$k$k$k$k$k$k$k$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(21),NexaSwitch::TurnOn), (*b"S$kk$$k$k$k$k$k$k$kk$$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(21),NexaSwitch::TurnOff), (*b"S$kk$$k$k$k$k$k$k$kk$$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(22),NexaSwitch::TurnOn), (*b"S$kk$$k$k$k$k$k$k$k$k$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(22),NexaSwitch::TurnOff), (*b"S$kk$$k$k$k$k$k$k$k$k$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(23),NexaSwitch::TurnOn), (*b"S$kk$$k$k$k$k$k$k$kk$$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(23),NexaSwitch::TurnOff), (*b"S$kk$$k$k$k$k$k$k$kk$$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(24),NexaSwitch::TurnOn), (*b"S$kk$$k$k$k$k$k$k$k$k$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(24),NexaSwitch::TurnOff), (*b"S$kk$$k$k$k$k$k$k$k$k$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(25),NexaSwitch::TurnOn), (*b"S$kk$$k$k$k$k$k$k$kk$$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(25),NexaSwitch::TurnOff), (*b"S$kk$$k$k$k$k$k$k$kk$$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(26),NexaSwitch::TurnOn), (*b"S$kk$$k$k$k$k$k$k$k$k$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(26),NexaSwitch::TurnOff), (*b"S$kk$$k$k$k$k$k$k$k$k$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(27),NexaSwitch::TurnOn), (*b"S$kk$$k$k$k$k$k$k$kk$$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(27),NexaSwitch::TurnOff), (*b"S$kk$$k$k$k$k$k$k$kk$$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(28),NexaSwitch::TurnOn), (*b"S$kk$$k$k$k$k$k$k$k$k$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(28),NexaSwitch::TurnOff), (*b"S$kk$$k$k$k$k$k$k$k$k$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(29),NexaSwitch::TurnOn), (*b"S$kk$$k$k$k$k$k$k$kk$$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(29),NexaSwitch::TurnOff), (*b"S$kk$$k$k$k$k$k$k$kk$$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(30),NexaSwitch::TurnOn), (*b"S$kk$$k$k$k$k$k$k$k$k$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(30),NexaSwitch::TurnOff), (*b"S$kk$$k$k$k$k$k$k$k$k$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(31),NexaSwitch::TurnOn), (*b"S$kk$$k$k$k$k$k$k$kk$$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(31),NexaSwitch::TurnOff), (*b"S$kk$$k$k$k$k$k$k$kk$$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(32),NexaSwitch::TurnOn), (*b"S$k$k$kk$$k$k$k$k$k$k$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(32),NexaSwitch::TurnOff), (*b"S$k$k$kk$$k$k$k$k$k$k$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(33),NexaSwitch::TurnOn), (*b"S$k$k$kk$$k$k$k$k$kk$$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(33),NexaSwitch::TurnOff), (*b"S$k$k$kk$$k$k$k$k$kk$$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(34),NexaSwitch::TurnOn), (*b"S$k$k$kk$$k$k$k$k$k$k$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(34),NexaSwitch::TurnOff), (*b"S$k$k$kk$$k$k$k$k$k$k$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(35),NexaSwitch::TurnOn), (*b"S$k$k$kk$$k$k$k$k$kk$$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(35),NexaSwitch::TurnOff), (*b"S$k$k$kk$$k$k$k$k$kk$$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(36),NexaSwitch::TurnOn), (*b"S$k$k$kk$$k$k$k$k$k$k$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(36),NexaSwitch::TurnOff), (*b"S$k$k$kk$$k$k$k$k$k$k$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(37),NexaSwitch::TurnOn), (*b"S$k$k$kk$$k$k$k$k$kk$$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(37),NexaSwitch::TurnOff), (*b"S$k$k$kk$$k$k$k$k$kk$$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(38),NexaSwitch::TurnOn), (*b"S$k$k$kk$$k$k$k$k$k$k$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(38),NexaSwitch::TurnOff), (*b"S$k$k$kk$$k$k$k$k$k$k$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(39),NexaSwitch::TurnOn), (*b"S$k$k$kk$$k$k$k$k$kk$$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(39),NexaSwitch::TurnOff), (*b"S$k$k$kk$$k$k$k$k$kk$$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(40),NexaSwitch::TurnOn), (*b"S$k$k$kk$$k$k$k$k$k$k$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(40),NexaSwitch::TurnOff), (*b"S$k$k$kk$$k$k$k$k$k$k$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(41),NexaSwitch::TurnOn), (*b"S$k$k$kk$$k$k$k$k$kk$$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(41),NexaSwitch::TurnOff), (*b"S$k$k$kk$$k$k$k$k$kk$$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(42),NexaSwitch::TurnOn), (*b"S$k$k$kk$$k$k$k$k$k$k$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(42),NexaSwitch::TurnOff), (*b"S$k$k$kk$$k$k$k$k$k$k$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(43),NexaSwitch::TurnOn), (*b"S$k$k$kk$$k$k$k$k$kk$$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(43),NexaSwitch::TurnOff), (*b"S$k$k$kk$$k$k$k$k$kk$$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(44),NexaSwitch::TurnOn), (*b"S$k$k$kk$$k$k$k$k$k$k$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(44),NexaSwitch::TurnOff), (*b"S$k$k$kk$$k$k$k$k$k$k$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(45),NexaSwitch::TurnOn), (*b"S$k$k$kk$$k$k$k$k$kk$$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(45),NexaSwitch::TurnOff), (*b"S$k$k$kk$$k$k$k$k$kk$$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(46),NexaSwitch::TurnOn), (*b"S$k$k$kk$$k$k$k$k$k$k$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(46),NexaSwitch::TurnOff), (*b"S$k$k$kk$$k$k$k$k$k$k$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(47),NexaSwitch::TurnOn), (*b"S$k$k$kk$$k$k$k$k$kk$$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(47),NexaSwitch::TurnOff), (*b"S$k$k$kk$$k$k$k$k$kk$$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(48),NexaSwitch::TurnOn), (*b"S$kk$$kk$$k$k$k$k$k$k$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(48),NexaSwitch::TurnOff), (*b"S$kk$$kk$$k$k$k$k$k$k$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(49),NexaSwitch::TurnOn), (*b"S$kk$$kk$$k$k$k$k$kk$$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(49),NexaSwitch::TurnOff), (*b"S$kk$$kk$$k$k$k$k$kk$$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(50),NexaSwitch::TurnOn), (*b"S$kk$$kk$$k$k$k$k$k$k$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(50),NexaSwitch::TurnOff), (*b"S$kk$$kk$$k$k$k$k$k$k$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(51),NexaSwitch::TurnOn), (*b"S$kk$$kk$$k$k$k$k$kk$$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(51),NexaSwitch::TurnOff), (*b"S$kk$$kk$$k$k$k$k$kk$$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(52),NexaSwitch::TurnOn), (*b"S$kk$$kk$$k$k$k$k$k$k$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(52),NexaSwitch::TurnOff), (*b"S$kk$$kk$$k$k$k$k$k$k$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(53),NexaSwitch::TurnOn), (*b"S$kk$$kk$$k$k$k$k$kk$$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(53),NexaSwitch::TurnOff), (*b"S$kk$$kk$$k$k$k$k$kk$$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(54),NexaSwitch::TurnOn), (*b"S$kk$$kk$$k$k$k$k$k$k$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(54),NexaSwitch::TurnOff), (*b"S$kk$$kk$$k$k$k$k$k$k$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(55),NexaSwitch::TurnOn), (*b"S$kk$$kk$$k$k$k$k$kk$$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(55),NexaSwitch::TurnOff), (*b"S$kk$$kk$$k$k$k$k$kk$$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(56),NexaSwitch::TurnOn), (*b"S$kk$$kk$$k$k$k$k$k$k$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(56),NexaSwitch::TurnOff), (*b"S$kk$$kk$$k$k$k$k$k$k$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(57),NexaSwitch::TurnOn), (*b"S$kk$$kk$$k$k$k$k$kk$$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(57),NexaSwitch::TurnOff), (*b"S$kk$$kk$$k$k$k$k$kk$$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(58),NexaSwitch::TurnOn), (*b"S$kk$$kk$$k$k$k$k$k$k$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(58),NexaSwitch::TurnOff), (*b"S$kk$$kk$$k$k$k$k$k$k$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(59),NexaSwitch::TurnOn), (*b"S$kk$$kk$$k$k$k$k$kk$$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(59),NexaSwitch::TurnOff), (*b"S$kk$$kk$$k$k$k$k$kk$$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(60),NexaSwitch::TurnOn), (*b"S$kk$$kk$$k$k$k$k$k$k$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(60),NexaSwitch::TurnOff), (*b"S$kk$$kk$$k$k$k$k$k$k$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(61),NexaSwitch::TurnOn), (*b"S$kk$$kk$$k$k$k$k$kk$$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(61),NexaSwitch::TurnOff), (*b"S$kk$$kk$$k$k$k$k$kk$$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(62),NexaSwitch::TurnOn), (*b"S$kk$$kk$$k$k$k$k$k$k$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(62),NexaSwitch::TurnOff), (*b"S$kk$$kk$$k$k$k$k$k$k$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(63),NexaSwitch::TurnOn), (*b"S$kk$$kk$$k$k$k$k$kk$$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(63),NexaSwitch::TurnOff), (*b"S$kk$$kk$$k$k$k$k$kk$$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(64),NexaSwitch::TurnOn), (*b"S$k$k$k$k$kk$$k$k$k$k$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(64),NexaSwitch::TurnOff), (*b"S$k$k$k$k$kk$$k$k$k$k$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(65),NexaSwitch::TurnOn), (*b"S$k$k$k$k$kk$$k$k$kk$$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(65),NexaSwitch::TurnOff), (*b"S$k$k$k$k$kk$$k$k$kk$$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(66),NexaSwitch::TurnOn), (*b"S$k$k$k$k$kk$$k$k$k$k$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(66),NexaSwitch::TurnOff), (*b"S$k$k$k$k$kk$$k$k$k$k$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(67),NexaSwitch::TurnOn), (*b"S$k$k$k$k$kk$$k$k$kk$$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(67),NexaSwitch::TurnOff), (*b"S$k$k$k$k$kk$$k$k$kk$$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(68),NexaSwitch::TurnOn), (*b"S$k$k$k$k$kk$$k$k$k$k$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(68),NexaSwitch::TurnOff), (*b"S$k$k$k$k$kk$$k$k$k$k$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(69),NexaSwitch::TurnOn), (*b"S$k$k$k$k$kk$$k$k$kk$$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(69),NexaSwitch::TurnOff), (*b"S$k$k$k$k$kk$$k$k$kk$$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(70),NexaSwitch::TurnOn), (*b"S$k$k$k$k$kk$$k$k$k$k$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(70),NexaSwitch::TurnOff), (*b"S$k$k$k$k$kk$$k$k$k$k$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(71),NexaSwitch::TurnOn), (*b"S$k$k$k$k$kk$$k$k$kk$$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(71),NexaSwitch::TurnOff), (*b"S$k$k$k$k$kk$$k$k$kk$$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(72),NexaSwitch::TurnOn), (*b"S$k$k$k$k$kk$$k$k$k$k$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(72),NexaSwitch::TurnOff), (*b"S$k$k$k$k$kk$$k$k$k$k$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(73),NexaSwitch::TurnOn), (*b"S$k$k$k$k$kk$$k$k$kk$$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(73),NexaSwitch::TurnOff), (*b"S$k$k$k$k$kk$$k$k$kk$$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(74),NexaSwitch::TurnOn), (*b"S$k$k$k$k$kk$$k$k$k$k$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(74),NexaSwitch::TurnOff), (*b"S$k$k$k$k$kk$$k$k$k$k$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(75),NexaSwitch::TurnOn), (*b"S$k$k$k$k$kk$$k$k$kk$$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(75),NexaSwitch::TurnOff), (*b"S$k$k$k$k$kk$$k$k$kk$$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(76),NexaSwitch::TurnOn), (*b"S$k$k$k$k$kk$$k$k$k$k$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(76),NexaSwitch::TurnOff), (*b"S$k$k$k$k$kk$$k$k$k$k$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(77),NexaSwitch::TurnOn), (*b"S$k$k$k$k$kk$$k$k$kk$$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(77),NexaSwitch::TurnOff), (*b"S$k$k$k$k$kk$$k$k$kk$$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(78),NexaSwitch::TurnOn), (*b"S$k$k$k$k$kk$$k$k$k$k$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(78),NexaSwitch::TurnOff), (*b"S$k$k$k$k$kk$$k$k$k$k$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(79),NexaSwitch::TurnOn), (*b"S$k$k$k$k$kk$$k$k$kk$$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(79),NexaSwitch::TurnOff), (*b"S$k$k$k$k$kk$$k$k$kk$$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(80),NexaSwitch::TurnOn), (*b"S$kk$$k$k$kk$$k$k$k$k$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(80),NexaSwitch::TurnOff), (*b"S$kk$$k$k$kk$$k$k$k$k$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(81),NexaSwitch::TurnOn), (*b"S$kk$$k$k$kk$$k$k$kk$$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(81),NexaSwitch::TurnOff), (*b"S$kk$$k$k$kk$$k$k$kk$$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(82),NexaSwitch::TurnOn), (*b"S$kk$$k$k$kk$$k$k$k$k$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(82),NexaSwitch::TurnOff), (*b"S$kk$$k$k$kk$$k$k$k$k$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(83),NexaSwitch::TurnOn), (*b"S$kk$$k$k$kk$$k$k$kk$$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(83),NexaSwitch::TurnOff), (*b"S$kk$$k$k$kk$$k$k$kk$$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(84),NexaSwitch::TurnOn), (*b"S$kk$$k$k$kk$$k$k$k$k$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(84),NexaSwitch::TurnOff), (*b"S$kk$$k$k$kk$$k$k$k$k$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(85),NexaSwitch::TurnOn), (*b"S$kk$$k$k$kk$$k$k$kk$$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(85),NexaSwitch::TurnOff), (*b"S$kk$$k$k$kk$$k$k$kk$$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(86),NexaSwitch::TurnOn), (*b"S$kk$$k$k$kk$$k$k$k$k$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(86),NexaSwitch::TurnOff), (*b"S$kk$$k$k$kk$$k$k$k$k$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(87),NexaSwitch::TurnOn), (*b"S$kk$$k$k$kk$$k$k$kk$$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(87),NexaSwitch::TurnOff), (*b"S$kk$$k$k$kk$$k$k$kk$$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(88),NexaSwitch::TurnOn), (*b"S$kk$$k$k$kk$$k$k$k$k$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(88),NexaSwitch::TurnOff), (*b"S$kk$$k$k$kk$$k$k$k$k$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(89),NexaSwitch::TurnOn), (*b"S$kk$$k$k$kk$$k$k$kk$$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(89),NexaSwitch::TurnOff), (*b"S$kk$$k$k$kk$$k$k$kk$$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(90),NexaSwitch::TurnOn), (*b"S$kk$$k$k$kk$$k$k$k$k$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(90),NexaSwitch::TurnOff), (*b"S$kk$$k$k$kk$$k$k$k$k$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(91),NexaSwitch::TurnOn), (*b"S$kk$$k$k$kk$$k$k$kk$$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(91),NexaSwitch::TurnOff), (*b"S$kk$$k$k$kk$$k$k$kk$$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(92),NexaSwitch::TurnOn), (*b"S$kk$$k$k$kk$$k$k$k$k$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(92),NexaSwitch::TurnOff), (*b"S$kk$$k$k$kk$$k$k$k$k$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(93),NexaSwitch::TurnOn), (*b"S$kk$$k$k$kk$$k$k$kk$$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(93),NexaSwitch::TurnOff), (*b"S$kk$$k$k$kk$$k$k$kk$$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(94),NexaSwitch::TurnOn), (*b"S$kk$$k$k$kk$$k$k$k$k$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(94),NexaSwitch::TurnOff), (*b"S$kk$$k$k$kk$$k$k$k$k$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(95),NexaSwitch::TurnOn), (*b"S$kk$$k$k$kk$$k$k$kk$$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(95),NexaSwitch::TurnOff), (*b"S$kk$$k$k$kk$$k$k$kk$$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(96),NexaSwitch::TurnOn), (*b"S$k$k$kk$$kk$$k$k$k$k$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(96),NexaSwitch::TurnOff), (*b"S$k$k$kk$$kk$$k$k$k$k$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(97),NexaSwitch::TurnOn), (*b"S$k$k$kk$$kk$$k$k$kk$$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(97),NexaSwitch::TurnOff), (*b"S$k$k$kk$$kk$$k$k$kk$$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(98),NexaSwitch::TurnOn), (*b"S$k$k$kk$$kk$$k$k$k$k$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(98),NexaSwitch::TurnOff), (*b"S$k$k$kk$$kk$$k$k$k$k$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(99),NexaSwitch::TurnOn), (*b"S$k$k$kk$$kk$$k$k$kk$$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(99),NexaSwitch::TurnOff), (*b"S$k$k$kk$$kk$$k$k$kk$$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(100),NexaSwitch::TurnOn), (*b"S$k$k$kk$$kk$$k$k$k$k$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(100),NexaSwitch::TurnOff), (*b"S$k$k$kk$$kk$$k$k$k$k$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(101),NexaSwitch::TurnOn), (*b"S$k$k$kk$$kk$$k$k$kk$$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(101),NexaSwitch::TurnOff), (*b"S$k$k$kk$$kk$$k$k$kk$$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(102),NexaSwitch::TurnOn), (*b"S$k$k$kk$$kk$$k$k$k$k$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(102),NexaSwitch::TurnOff), (*b"S$k$k$kk$$kk$$k$k$k$k$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(103),NexaSwitch::TurnOn), (*b"S$k$k$kk$$kk$$k$k$kk$$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(103),NexaSwitch::TurnOff), (*b"S$k$k$kk$$kk$$k$k$kk$$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(104),NexaSwitch::TurnOn), (*b"S$k$k$kk$$kk$$k$k$k$k$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(104),NexaSwitch::TurnOff), (*b"S$k$k$kk$$kk$$k$k$k$k$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(105),NexaSwitch::TurnOn), (*b"S$k$k$kk$$kk$$k$k$kk$$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(105),NexaSwitch::TurnOff), (*b"S$k$k$kk$$kk$$k$k$kk$$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(106),NexaSwitch::TurnOn), (*b"S$k$k$kk$$kk$$k$k$k$k$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(106),NexaSwitch::TurnOff), (*b"S$k$k$kk$$kk$$k$k$k$k$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(107),NexaSwitch::TurnOn), (*b"S$k$k$kk$$kk$$k$k$kk$$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(107),NexaSwitch::TurnOff), (*b"S$k$k$kk$$kk$$k$k$kk$$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(108),NexaSwitch::TurnOn), (*b"S$k$k$kk$$kk$$k$k$k$k$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(108),NexaSwitch::TurnOff), (*b"S$k$k$kk$$kk$$k$k$k$k$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(109),NexaSwitch::TurnOn), (*b"S$k$k$kk$$kk$$k$k$kk$$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(109),NexaSwitch::TurnOff), (*b"S$k$k$kk$$kk$$k$k$kk$$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(110),NexaSwitch::TurnOn), (*b"S$k$k$kk$$kk$$k$k$k$k$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(110),NexaSwitch::TurnOff), (*b"S$k$k$kk$$kk$$k$k$k$k$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(111),NexaSwitch::TurnOn), (*b"S$k$k$kk$$kk$$k$k$kk$$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(111),NexaSwitch::TurnOff), (*b"S$k$k$kk$$kk$$k$k$kk$$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(112),NexaSwitch::TurnOn), (*b"S$kk$$kk$$kk$$k$k$k$k$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(112),NexaSwitch::TurnOff), (*b"S$kk$$kk$$kk$$k$k$k$k$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(113),NexaSwitch::TurnOn), (*b"S$kk$$kk$$kk$$k$k$kk$$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(113),NexaSwitch::TurnOff), (*b"S$kk$$kk$$kk$$k$k$kk$$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(114),NexaSwitch::TurnOn), (*b"S$kk$$kk$$kk$$k$k$k$k$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(114),NexaSwitch::TurnOff), (*b"S$kk$$kk$$kk$$k$k$k$k$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(115),NexaSwitch::TurnOn), (*b"S$kk$$kk$$kk$$k$k$kk$$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(115),NexaSwitch::TurnOff), (*b"S$kk$$kk$$kk$$k$k$kk$$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(116),NexaSwitch::TurnOn), (*b"S$kk$$kk$$kk$$k$k$k$k$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(116),NexaSwitch::TurnOff), (*b"S$kk$$kk$$kk$$k$k$k$k$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(117),NexaSwitch::TurnOn), (*b"S$kk$$kk$$kk$$k$k$kk$$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(117),NexaSwitch::TurnOff), (*b"S$kk$$kk$$kk$$k$k$kk$$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(118),NexaSwitch::TurnOn), (*b"S$kk$$kk$$kk$$k$k$k$k$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(118),NexaSwitch::TurnOff), (*b"S$kk$$kk$$kk$$k$k$k$k$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(119),NexaSwitch::TurnOn), (*b"S$kk$$kk$$kk$$k$k$kk$$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(119),NexaSwitch::TurnOff), (*b"S$kk$$kk$$kk$$k$k$kk$$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(120),NexaSwitch::TurnOn), (*b"S$kk$$kk$$kk$$k$k$k$k$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(120),NexaSwitch::TurnOff), (*b"S$kk$$kk$$kk$$k$k$k$k$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(121),NexaSwitch::TurnOn), (*b"S$kk$$kk$$kk$$k$k$kk$$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(121),NexaSwitch::TurnOff), (*b"S$kk$$kk$$kk$$k$k$kk$$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(122),NexaSwitch::TurnOn), (*b"S$kk$$kk$$kk$$k$k$k$k$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(122),NexaSwitch::TurnOff), (*b"S$kk$$kk$$kk$$k$k$k$k$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(123),NexaSwitch::TurnOn), (*b"S$kk$$kk$$kk$$k$k$kk$$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(123),NexaSwitch::TurnOff), (*b"S$kk$$kk$$kk$$k$k$kk$$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(124),NexaSwitch::TurnOn), (*b"S$kk$$kk$$kk$$k$k$k$k$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(124),NexaSwitch::TurnOff), (*b"S$kk$$kk$$kk$$k$k$k$k$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(125),NexaSwitch::TurnOn), (*b"S$kk$$kk$$kk$$k$k$kk$$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(125),NexaSwitch::TurnOff), (*b"S$kk$$kk$$kk$$k$k$kk$$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(126),NexaSwitch::TurnOn), (*b"S$kk$$kk$$kk$$k$k$k$k$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(126),NexaSwitch::TurnOff), (*b"S$kk$$kk$$kk$$k$k$k$k$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(127),NexaSwitch::TurnOn), (*b"S$kk$$kk$$kk$$k$k$kk$$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(127),NexaSwitch::TurnOff), (*b"S$kk$$kk$$kk$$k$k$kk$$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(128),NexaSwitch::TurnOn), (*b"S$k$k$k$k$k$k$kk$$k$k$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(128),NexaSwitch::TurnOff), (*b"S$k$k$k$k$k$k$kk$$k$k$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(129),NexaSwitch::TurnOn), (*b"S$k$k$k$k$k$k$kk$$kk$$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(129),NexaSwitch::TurnOff), (*b"S$k$k$k$k$k$k$kk$$kk$$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(130),NexaSwitch::TurnOn), (*b"S$k$k$k$k$k$k$kk$$k$k$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(130),NexaSwitch::TurnOff), (*b"S$k$k$k$k$k$k$kk$$k$k$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(131),NexaSwitch::TurnOn), (*b"S$k$k$k$k$k$k$kk$$kk$$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(131),NexaSwitch::TurnOff), (*b"S$k$k$k$k$k$k$kk$$kk$$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(132),NexaSwitch::TurnOn), (*b"S$k$k$k$k$k$k$kk$$k$k$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(132),NexaSwitch::TurnOff), (*b"S$k$k$k$k$k$k$kk$$k$k$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(133),NexaSwitch::TurnOn), (*b"S$k$k$k$k$k$k$kk$$kk$$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(133),NexaSwitch::TurnOff), (*b"S$k$k$k$k$k$k$kk$$kk$$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(134),NexaSwitch::TurnOn), (*b"S$k$k$k$k$k$k$kk$$k$k$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(134),NexaSwitch::TurnOff), (*b"S$k$k$k$k$k$k$kk$$k$k$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(135),NexaSwitch::TurnOn), (*b"S$k$k$k$k$k$k$kk$$kk$$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(135),NexaSwitch::TurnOff), (*b"S$k$k$k$k$k$k$kk$$kk$$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(136),NexaSwitch::TurnOn), (*b"S$k$k$k$k$k$k$kk$$k$k$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(136),NexaSwitch::TurnOff), (*b"S$k$k$k$k$k$k$kk$$k$k$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(137),NexaSwitch::TurnOn), (*b"S$k$k$k$k$k$k$kk$$kk$$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(137),NexaSwitch::TurnOff), (*b"S$k$k$k$k$k$k$kk$$kk$$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(138),NexaSwitch::TurnOn), (*b"S$k$k$k$k$k$k$kk$$k$k$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(138),NexaSwitch::TurnOff), (*b"S$k$k$k$k$k$k$kk$$k$k$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(139),NexaSwitch::TurnOn), (*b"S$k$k$k$k$k$k$kk$$kk$$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(139),NexaSwitch::TurnOff), (*b"S$k$k$k$k$k$k$kk$$kk$$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(140),NexaSwitch::TurnOn), (*b"S$k$k$k$k$k$k$kk$$k$k$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(140),NexaSwitch::TurnOff), (*b"S$k$k$k$k$k$k$kk$$k$k$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(141),NexaSwitch::TurnOn), (*b"S$k$k$k$k$k$k$kk$$kk$$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(141),NexaSwitch::TurnOff), (*b"S$k$k$k$k$k$k$kk$$kk$$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(142),NexaSwitch::TurnOn), (*b"S$k$k$k$k$k$k$kk$$k$k$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(142),NexaSwitch::TurnOff), (*b"S$k$k$k$k$k$k$kk$$k$k$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(143),NexaSwitch::TurnOn), (*b"S$k$k$k$k$k$k$kk$$kk$$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(143),NexaSwitch::TurnOff), (*b"S$k$k$k$k$k$k$kk$$kk$$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(144),NexaSwitch::TurnOn), (*b"S$kk$$k$k$k$k$kk$$k$k$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(144),NexaSwitch::TurnOff), (*b"S$kk$$k$k$k$k$kk$$k$k$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(145),NexaSwitch::TurnOn), (*b"S$kk$$k$k$k$k$kk$$kk$$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(145),NexaSwitch::TurnOff), (*b"S$kk$$k$k$k$k$kk$$kk$$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(146),NexaSwitch::TurnOn), (*b"S$kk$$k$k$k$k$kk$$k$k$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(146),NexaSwitch::TurnOff), (*b"S$kk$$k$k$k$k$kk$$k$k$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(147),NexaSwitch::TurnOn), (*b"S$kk$$k$k$k$k$kk$$kk$$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(147),NexaSwitch::TurnOff), (*b"S$kk$$k$k$k$k$kk$$kk$$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(148),NexaSwitch::TurnOn), (*b"S$kk$$k$k$k$k$kk$$k$k$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(148),NexaSwitch::TurnOff), (*b"S$kk$$k$k$k$k$kk$$k$k$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(149),NexaSwitch::TurnOn), (*b"S$kk$$k$k$k$k$kk$$kk$$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(149),NexaSwitch::TurnOff), (*b"S$kk$$k$k$k$k$kk$$kk$$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(150),NexaSwitch::TurnOn), (*b"S$kk$$k$k$k$k$kk$$k$k$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(150),NexaSwitch::TurnOff), (*b"S$kk$$k$k$k$k$kk$$k$k$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(151),NexaSwitch::TurnOn), (*b"S$kk$$k$k$k$k$kk$$kk$$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(151),NexaSwitch::TurnOff), (*b"S$kk$$k$k$k$k$kk$$kk$$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(152),NexaSwitch::TurnOn), (*b"S$kk$$k$k$k$k$kk$$k$k$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(152),NexaSwitch::TurnOff), (*b"S$kk$$k$k$k$k$kk$$k$k$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(153),NexaSwitch::TurnOn), (*b"S$kk$$k$k$k$k$kk$$kk$$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(153),NexaSwitch::TurnOff), (*b"S$kk$$k$k$k$k$kk$$kk$$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(154),NexaSwitch::TurnOn), (*b"S$kk$$k$k$k$k$kk$$k$k$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(154),NexaSwitch::TurnOff), (*b"S$kk$$k$k$k$k$kk$$k$k$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(155),NexaSwitch::TurnOn), (*b"S$kk$$k$k$k$k$kk$$kk$$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(155),NexaSwitch::TurnOff), (*b"S$kk$$k$k$k$k$kk$$kk$$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(156),NexaSwitch::TurnOn), (*b"S$kk$$k$k$k$k$kk$$k$k$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(156),NexaSwitch::TurnOff), (*b"S$kk$$k$k$k$k$kk$$k$k$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(157),NexaSwitch::TurnOn), (*b"S$kk$$k$k$k$k$kk$$kk$$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(157),NexaSwitch::TurnOff), (*b"S$kk$$k$k$k$k$kk$$kk$$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(158),NexaSwitch::TurnOn), (*b"S$kk$$k$k$k$k$kk$$k$k$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(158),NexaSwitch::TurnOff), (*b"S$kk$$k$k$k$k$kk$$k$k$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(159),NexaSwitch::TurnOn), (*b"S$kk$$k$k$k$k$kk$$kk$$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(159),NexaSwitch::TurnOff), (*b"S$kk$$k$k$k$k$kk$$kk$$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(160),NexaSwitch::TurnOn), (*b"S$k$k$kk$$k$k$kk$$k$k$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(160),NexaSwitch::TurnOff), (*b"S$k$k$kk$$k$k$kk$$k$k$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(161),NexaSwitch::TurnOn), (*b"S$k$k$kk$$k$k$kk$$kk$$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(161),NexaSwitch::TurnOff), (*b"S$k$k$kk$$k$k$kk$$kk$$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(162),NexaSwitch::TurnOn), (*b"S$k$k$kk$$k$k$kk$$k$k$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(162),NexaSwitch::TurnOff), (*b"S$k$k$kk$$k$k$kk$$k$k$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(163),NexaSwitch::TurnOn), (*b"S$k$k$kk$$k$k$kk$$kk$$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(163),NexaSwitch::TurnOff), (*b"S$k$k$kk$$k$k$kk$$kk$$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(164),NexaSwitch::TurnOn), (*b"S$k$k$kk$$k$k$kk$$k$k$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(164),NexaSwitch::TurnOff), (*b"S$k$k$kk$$k$k$kk$$k$k$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(165),NexaSwitch::TurnOn), (*b"S$k$k$kk$$k$k$kk$$kk$$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(165),NexaSwitch::TurnOff), (*b"S$k$k$kk$$k$k$kk$$kk$$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(166),NexaSwitch::TurnOn), (*b"S$k$k$kk$$k$k$kk$$k$k$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(166),NexaSwitch::TurnOff), (*b"S$k$k$kk$$k$k$kk$$k$k$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(167),NexaSwitch::TurnOn), (*b"S$k$k$kk$$k$k$kk$$kk$$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(167),NexaSwitch::TurnOff), (*b"S$k$k$kk$$k$k$kk$$kk$$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(168),NexaSwitch::TurnOn), (*b"S$k$k$kk$$k$k$kk$$k$k$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(168),NexaSwitch::TurnOff), (*b"S$k$k$kk$$k$k$kk$$k$k$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(169),NexaSwitch::TurnOn), (*b"S$k$k$kk$$k$k$kk$$kk$$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(169),NexaSwitch::TurnOff), (*b"S$k$k$kk$$k$k$kk$$kk$$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(170),NexaSwitch::TurnOn), (*b"S$k$k$kk$$k$k$kk$$k$k$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(170),NexaSwitch::TurnOff), (*b"S$k$k$kk$$k$k$kk$$k$k$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(171),NexaSwitch::TurnOn), (*b"S$k$k$kk$$k$k$kk$$kk$$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(171),NexaSwitch::TurnOff), (*b"S$k$k$kk$$k$k$kk$$kk$$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(172),NexaSwitch::TurnOn), (*b"S$k$k$kk$$k$k$kk$$k$k$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(172),NexaSwitch::TurnOff), (*b"S$k$k$kk$$k$k$kk$$k$k$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(173),NexaSwitch::TurnOn), (*b"S$k$k$kk$$k$k$kk$$kk$$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(173),NexaSwitch::TurnOff), (*b"S$k$k$kk$$k$k$kk$$kk$$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(174),NexaSwitch::TurnOn), (*b"S$k$k$kk$$k$k$kk$$k$k$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(174),NexaSwitch::TurnOff), (*b"S$k$k$kk$$k$k$kk$$k$k$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(175),NexaSwitch::TurnOn), (*b"S$k$k$kk$$k$k$kk$$kk$$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(175),NexaSwitch::TurnOff), (*b"S$k$k$kk$$k$k$kk$$kk$$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(176),NexaSwitch::TurnOn), (*b"S$kk$$kk$$k$k$kk$$k$k$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(176),NexaSwitch::TurnOff), (*b"S$kk$$kk$$k$k$kk$$k$k$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(177),NexaSwitch::TurnOn), (*b"S$kk$$kk$$k$k$kk$$kk$$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(177),NexaSwitch::TurnOff), (*b"S$kk$$kk$$k$k$kk$$kk$$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(178),NexaSwitch::TurnOn), (*b"S$kk$$kk$$k$k$kk$$k$k$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(178),NexaSwitch::TurnOff), (*b"S$kk$$kk$$k$k$kk$$k$k$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(179),NexaSwitch::TurnOn), (*b"S$kk$$kk$$k$k$kk$$kk$$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(179),NexaSwitch::TurnOff), (*b"S$kk$$kk$$k$k$kk$$kk$$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(180),NexaSwitch::TurnOn), (*b"S$kk$$kk$$k$k$kk$$k$k$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(180),NexaSwitch::TurnOff), (*b"S$kk$$kk$$k$k$kk$$k$k$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(181),NexaSwitch::TurnOn), (*b"S$kk$$kk$$k$k$kk$$kk$$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(181),NexaSwitch::TurnOff), (*b"S$kk$$kk$$k$k$kk$$kk$$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(182),NexaSwitch::TurnOn), (*b"S$kk$$kk$$k$k$kk$$k$k$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(182),NexaSwitch::TurnOff), (*b"S$kk$$kk$$k$k$kk$$k$k$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(183),NexaSwitch::TurnOn), (*b"S$kk$$kk$$k$k$kk$$kk$$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(183),NexaSwitch::TurnOff), (*b"S$kk$$kk$$k$k$kk$$kk$$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(184),NexaSwitch::TurnOn), (*b"S$kk$$kk$$k$k$kk$$k$k$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(184),NexaSwitch::TurnOff), (*b"S$kk$$kk$$k$k$kk$$k$k$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(185),NexaSwitch::TurnOn), (*b"S$kk$$kk$$k$k$kk$$kk$$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(185),NexaSwitch::TurnOff), (*b"S$kk$$kk$$k$k$kk$$kk$$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(186),NexaSwitch::TurnOn), (*b"S$kk$$kk$$k$k$kk$$k$k$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(186),NexaSwitch::TurnOff), (*b"S$kk$$kk$$k$k$kk$$k$k$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(187),NexaSwitch::TurnOn), (*b"S$kk$$kk$$k$k$kk$$kk$$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(187),NexaSwitch::TurnOff), (*b"S$kk$$kk$$k$k$kk$$kk$$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(188),NexaSwitch::TurnOn), (*b"S$kk$$kk$$k$k$kk$$k$k$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(188),NexaSwitch::TurnOff), (*b"S$kk$$kk$$k$k$kk$$k$k$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(189),NexaSwitch::TurnOn), (*b"S$kk$$kk$$k$k$kk$$kk$$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(189),NexaSwitch::TurnOff), (*b"S$kk$$kk$$k$k$kk$$kk$$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(190),NexaSwitch::TurnOn), (*b"S$kk$$kk$$k$k$kk$$k$k$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(190),NexaSwitch::TurnOff), (*b"S$kk$$kk$$k$k$kk$$k$k$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(191),NexaSwitch::TurnOn), (*b"S$kk$$kk$$k$k$kk$$kk$$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(191),NexaSwitch::TurnOff), (*b"S$kk$$kk$$k$k$kk$$kk$$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(192),NexaSwitch::TurnOn), (*b"S$k$k$k$k$kk$$kk$$k$k$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(192),NexaSwitch::TurnOff), (*b"S$k$k$k$k$kk$$kk$$k$k$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(193),NexaSwitch::TurnOn), (*b"S$k$k$k$k$kk$$kk$$kk$$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(193),NexaSwitch::TurnOff), (*b"S$k$k$k$k$kk$$kk$$kk$$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(194),NexaSwitch::TurnOn), (*b"S$k$k$k$k$kk$$kk$$k$k$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(194),NexaSwitch::TurnOff), (*b"S$k$k$k$k$kk$$kk$$k$k$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(195),NexaSwitch::TurnOn), (*b"S$k$k$k$k$kk$$kk$$kk$$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(195),NexaSwitch::TurnOff), (*b"S$k$k$k$k$kk$$kk$$kk$$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(196),NexaSwitch::TurnOn), (*b"S$k$k$k$k$kk$$kk$$k$k$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(196),NexaSwitch::TurnOff), (*b"S$k$k$k$k$kk$$kk$$k$k$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(197),NexaSwitch::TurnOn), (*b"S$k$k$k$k$kk$$kk$$kk$$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(197),NexaSwitch::TurnOff), (*b"S$k$k$k$k$kk$$kk$$kk$$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(198),NexaSwitch::TurnOn), (*b"S$k$k$k$k$kk$$kk$$k$k$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(198),NexaSwitch::TurnOff), (*b"S$k$k$k$k$kk$$kk$$k$k$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(199),NexaSwitch::TurnOn), (*b"S$k$k$k$k$kk$$kk$$kk$$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(199),NexaSwitch::TurnOff), (*b"S$k$k$k$k$kk$$kk$$kk$$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(200),NexaSwitch::TurnOn), (*b"S$k$k$k$k$kk$$kk$$k$k$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(200),NexaSwitch::TurnOff), (*b"S$k$k$k$k$kk$$kk$$k$k$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(201),NexaSwitch::TurnOn), (*b"S$k$k$k$k$kk$$kk$$kk$$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(201),NexaSwitch::TurnOff), (*b"S$k$k$k$k$kk$$kk$$kk$$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(202),NexaSwitch::TurnOn), (*b"S$k$k$k$k$kk$$kk$$k$k$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(202),NexaSwitch::TurnOff), (*b"S$k$k$k$k$kk$$kk$$k$k$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(203),NexaSwitch::TurnOn), (*b"S$k$k$k$k$kk$$kk$$kk$$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(203),NexaSwitch::TurnOff), (*b"S$k$k$k$k$kk$$kk$$kk$$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(204),NexaSwitch::TurnOn), (*b"S$k$k$k$k$kk$$kk$$k$k$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(204),NexaSwitch::TurnOff), (*b"S$k$k$k$k$kk$$kk$$k$k$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(205),NexaSwitch::TurnOn), (*b"S$k$k$k$k$kk$$kk$$kk$$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(205),NexaSwitch::TurnOff), (*b"S$k$k$k$k$kk$$kk$$kk$$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(206),NexaSwitch::TurnOn), (*b"S$k$k$k$k$kk$$kk$$k$k$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(206),NexaSwitch::TurnOff), (*b"S$k$k$k$k$kk$$kk$$k$k$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(207),NexaSwitch::TurnOn), (*b"S$k$k$k$k$kk$$kk$$kk$$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(207),NexaSwitch::TurnOff), (*b"S$k$k$k$k$kk$$kk$$kk$$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(208),NexaSwitch::TurnOn), (*b"S$kk$$k$k$kk$$kk$$k$k$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(208),NexaSwitch::TurnOff), (*b"S$kk$$k$k$kk$$kk$$k$k$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(209),NexaSwitch::TurnOn), (*b"S$kk$$k$k$kk$$kk$$kk$$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(209),NexaSwitch::TurnOff), (*b"S$kk$$k$k$kk$$kk$$kk$$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(210),NexaSwitch::TurnOn), (*b"S$kk$$k$k$kk$$kk$$k$k$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(210),NexaSwitch::TurnOff), (*b"S$kk$$k$k$kk$$kk$$k$k$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(211),NexaSwitch::TurnOn), (*b"S$kk$$k$k$kk$$kk$$kk$$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(211),NexaSwitch::TurnOff), (*b"S$kk$$k$k$kk$$kk$$kk$$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(212),NexaSwitch::TurnOn), (*b"S$kk$$k$k$kk$$kk$$k$k$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(212),NexaSwitch::TurnOff), (*b"S$kk$$k$k$kk$$kk$$k$k$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(213),NexaSwitch::TurnOn), (*b"S$kk$$k$k$kk$$kk$$kk$$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(213),NexaSwitch::TurnOff), (*b"S$kk$$k$k$kk$$kk$$kk$$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(214),NexaSwitch::TurnOn), (*b"S$kk$$k$k$kk$$kk$$k$k$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(214),NexaSwitch::TurnOff), (*b"S$kk$$k$k$kk$$kk$$k$k$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(215),NexaSwitch::TurnOn), (*b"S$kk$$k$k$kk$$kk$$kk$$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(215),NexaSwitch::TurnOff), (*b"S$kk$$k$k$kk$$kk$$kk$$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(216),NexaSwitch::TurnOn), (*b"S$kk$$k$k$kk$$kk$$k$k$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(216),NexaSwitch::TurnOff), (*b"S$kk$$k$k$kk$$kk$$k$k$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(217),NexaSwitch::TurnOn), (*b"S$kk$$k$k$kk$$kk$$kk$$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(217),NexaSwitch::TurnOff), (*b"S$kk$$k$k$kk$$kk$$kk$$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(218),NexaSwitch::TurnOn), (*b"S$kk$$k$k$kk$$kk$$k$k$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(218),NexaSwitch::TurnOff), (*b"S$kk$$k$k$kk$$kk$$k$k$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(219),NexaSwitch::TurnOn), (*b"S$kk$$k$k$kk$$kk$$kk$$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(219),NexaSwitch::TurnOff), (*b"S$kk$$k$k$kk$$kk$$kk$$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(220),NexaSwitch::TurnOn), (*b"S$kk$$k$k$kk$$kk$$k$k$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(220),NexaSwitch::TurnOff), (*b"S$kk$$k$k$kk$$kk$$k$k$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(221),NexaSwitch::TurnOn), (*b"S$kk$$k$k$kk$$kk$$kk$$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(221),NexaSwitch::TurnOff), (*b"S$kk$$k$k$kk$$kk$$kk$$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(222),NexaSwitch::TurnOn), (*b"S$kk$$k$k$kk$$kk$$k$k$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(222),NexaSwitch::TurnOff), (*b"S$kk$$k$k$kk$$kk$$k$k$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(223),NexaSwitch::TurnOn), (*b"S$kk$$k$k$kk$$kk$$kk$$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(223),NexaSwitch::TurnOff), (*b"S$kk$$k$k$kk$$kk$$kk$$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(224),NexaSwitch::TurnOn), (*b"S$k$k$kk$$kk$$kk$$k$k$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(224),NexaSwitch::TurnOff), (*b"S$k$k$kk$$kk$$kk$$k$k$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(225),NexaSwitch::TurnOn), (*b"S$k$k$kk$$kk$$kk$$kk$$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(225),NexaSwitch::TurnOff), (*b"S$k$k$kk$$kk$$kk$$kk$$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(226),NexaSwitch::TurnOn), (*b"S$k$k$kk$$kk$$kk$$k$k$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(226),NexaSwitch::TurnOff), (*b"S$k$k$kk$$kk$$kk$$k$k$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(227),NexaSwitch::TurnOn), (*b"S$k$k$kk$$kk$$kk$$kk$$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(227),NexaSwitch::TurnOff), (*b"S$k$k$kk$$kk$$kk$$kk$$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(228),NexaSwitch::TurnOn), (*b"S$k$k$kk$$kk$$kk$$k$k$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(228),NexaSwitch::TurnOff), (*b"S$k$k$kk$$kk$$kk$$k$k$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(229),NexaSwitch::TurnOn), (*b"S$k$k$kk$$kk$$kk$$kk$$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(229),NexaSwitch::TurnOff), (*b"S$k$k$kk$$kk$$kk$$kk$$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(230),NexaSwitch::TurnOn), (*b"S$k$k$kk$$kk$$kk$$k$k$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(230),NexaSwitch::TurnOff), (*b"S$k$k$kk$$kk$$kk$$k$k$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(231),NexaSwitch::TurnOn), (*b"S$k$k$kk$$kk$$kk$$kk$$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(231),NexaSwitch::TurnOff), (*b"S$k$k$kk$$kk$$kk$$kk$$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(232),NexaSwitch::TurnOn), (*b"S$k$k$kk$$kk$$kk$$k$k$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(232),NexaSwitch::TurnOff), (*b"S$k$k$kk$$kk$$kk$$k$k$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(233),NexaSwitch::TurnOn), (*b"S$k$k$kk$$kk$$kk$$kk$$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(233),NexaSwitch::TurnOff), (*b"S$k$k$kk$$kk$$kk$$kk$$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(234),NexaSwitch::TurnOn), (*b"S$k$k$kk$$kk$$kk$$k$k$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(234),NexaSwitch::TurnOff), (*b"S$k$k$kk$$kk$$kk$$k$k$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(235),NexaSwitch::TurnOn), (*b"S$k$k$kk$$kk$$kk$$kk$$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(235),NexaSwitch::TurnOff), (*b"S$k$k$kk$$kk$$kk$$kk$$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(236),NexaSwitch::TurnOn), (*b"S$k$k$kk$$kk$$kk$$k$k$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(236),NexaSwitch::TurnOff), (*b"S$k$k$kk$$kk$$kk$$k$k$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(237),NexaSwitch::TurnOn), (*b"S$k$k$kk$$kk$$kk$$kk$$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(237),NexaSwitch::TurnOff), (*b"S$k$k$kk$$kk$$kk$$kk$$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(238),NexaSwitch::TurnOn), (*b"S$k$k$kk$$kk$$kk$$k$k$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(238),NexaSwitch::TurnOff), (*b"S$k$k$kk$$kk$$kk$$k$k$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(239),NexaSwitch::TurnOn), (*b"S$k$k$kk$$kk$$kk$$kk$$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(239),NexaSwitch::TurnOff), (*b"S$k$k$kk$$kk$$kk$$kk$$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(240),NexaSwitch::TurnOn), (*b"S$kk$$kk$$kk$$kk$$k$k$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(240),NexaSwitch::TurnOff), (*b"S$kk$$kk$$kk$$kk$$k$k$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(241),NexaSwitch::TurnOn), (*b"S$kk$$kk$$kk$$kk$$kk$$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(241),NexaSwitch::TurnOff), (*b"S$kk$$kk$$kk$$kk$$kk$$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(242),NexaSwitch::TurnOn), (*b"S$kk$$kk$$kk$$kk$$k$k$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(242),NexaSwitch::TurnOff), (*b"S$kk$$kk$$kk$$kk$$k$k$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(243),NexaSwitch::TurnOn), (*b"S$kk$$kk$$kk$$kk$$kk$$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(243),NexaSwitch::TurnOff), (*b"S$kk$$kk$$kk$$kk$$kk$$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(244),NexaSwitch::TurnOn), (*b"S$kk$$kk$$kk$$kk$$k$k$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(244),NexaSwitch::TurnOff), (*b"S$kk$$kk$$kk$$kk$$k$k$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(245),NexaSwitch::TurnOn), (*b"S$kk$$kk$$kk$$kk$$kk$$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(245),NexaSwitch::TurnOff), (*b"S$kk$$kk$$kk$$kk$$kk$$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(246),NexaSwitch::TurnOn), (*b"S$kk$$kk$$kk$$kk$$k$k$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(246),NexaSwitch::TurnOff), (*b"S$kk$$kk$$kk$$kk$$k$k$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(247),NexaSwitch::TurnOn), (*b"S$kk$$kk$$kk$$kk$$kk$$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(247),NexaSwitch::TurnOff), (*b"S$kk$$kk$$kk$$kk$$kk$$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(248),NexaSwitch::TurnOn), (*b"S$kk$$kk$$kk$$kk$$k$k$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(248),NexaSwitch::TurnOff), (*b"S$kk$$kk$$kk$$kk$$k$k$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(249),NexaSwitch::TurnOn), (*b"S$kk$$kk$$kk$$kk$$kk$$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(249),NexaSwitch::TurnOff), (*b"S$kk$$kk$$kk$$kk$$kk$$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(250),NexaSwitch::TurnOn), (*b"S$kk$$kk$$kk$$kk$$k$k$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(250),NexaSwitch::TurnOff), (*b"S$kk$$kk$$kk$$kk$$k$k$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(251),NexaSwitch::TurnOn), (*b"S$kk$$kk$$kk$$kk$$kk$$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(251),NexaSwitch::TurnOff), (*b"S$kk$$kk$$kk$$kk$$kk$$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(252),NexaSwitch::TurnOn), (*b"S$kk$$kk$$kk$$kk$$k$k$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(252),NexaSwitch::TurnOff), (*b"S$kk$$kk$$kk$$kk$$k$k$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(253),NexaSwitch::TurnOn), (*b"S$kk$$kk$$kk$$kk$$kk$$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(253),NexaSwitch::TurnOff), (*b"S$kk$$kk$$kk$$kk$$kk$$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(254),NexaSwitch::TurnOn), (*b"S$kk$$kk$$kk$$kk$$k$k$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(254),NexaSwitch::TurnOff), (*b"S$kk$$kk$$kk$$kk$$k$k$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
    assert_eq!(fun(NexaCode::from(255),NexaSwitch::TurnOn), (*b"S$kk$$kk$$kk$$kk$$kk$$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+").into());
    assert_eq!(fun(NexaCode::from(255),NexaSwitch::TurnOff), (*b"S$kk$$kk$$kk$$kk$$kk$$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+").into());
}
