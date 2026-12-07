use crate::{nexa, telldus};
use std::{io, sync::Arc, time::Duration};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader, ReadHalf, WriteHalf},
    sync::{Mutex, mpsc},
};
use tokio_serial::SerialStream;

pub type Reader = BufReader<ReadHalf<SerialStream>>;
pub type Writer = Arc<Mutex<WriteHalf<SerialStream>>>;

pub fn open(
    path: &str,
    baud_rate: u32,
    timeout: Duration,
) -> Result<(Reader, Writer), Box<dyn std::error::Error>> {
    let builder = tokio_serial::new(path, baud_rate).timeout(timeout);
    let port = SerialStream::open(&builder)?;
    let (reader, writer) = tokio::io::split(port);
    Ok((BufReader::new(reader), Arc::new(Mutex::new(writer))))
}

pub async fn write_nexa(
    writer: &Writer,
    code: nexa::NexaCode,
    switch: nexa::NexaSwitch,
) -> io::Result<()> {
    writer
        .lock()
        .await
        .write_all(&nexa::arc(code, switch))
        .await
}

pub async fn read_telldus(
    mut reader: Reader,
    tx: mpsc::Sender<telldus::Telldus>,
) -> Result<(), Box<dyn std::error::Error>> {
    loop {
        let mut buffer = Vec::new();
        reader.read_until(b'\n', &mut buffer).await?;
        let len = buffer.len();
        if len >= 4 {
            let line = String::from_utf8_lossy(&buffer[2..len - 2]);
            if let Some(message) = telldus::parse_me(&line) {
                tx.send(message).await?;
            }
        }
    }
}
