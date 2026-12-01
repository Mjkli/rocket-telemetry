use log::error;
use anyhow::Result;
use protocol::decode;
use serialport::SerialPort;
use tokio::sync::mpsc::Sender;
use websocket_server::{OutboundData};
use protocol::telemetry_data::{TelemetryData};
use serde_json;
use crate::interface::outbound::OutboundMessages;

use crate::buffer::buffer::DataRingBuffer;

pub fn buf_reader<OutBoundData>(serial_port: &str, main_tx: Sender<OutboundData>) -> Result<()> {
    let mut port = serialport::new(serial_port, 9600)
        .data_bits(serialport::DataBits::Eight)
        .parity(serialport::Parity::None)
        .stop_bits(serialport::StopBits::One)
        .flow_control(serialport::FlowControl::None)
        .timeout(std::time::Duration::from_millis(100))
        .open()?;


    let mut inbound = [0u8; 12];
    let mut buffer = DataRingBuffer::new(256);

    loop {
        match port.read(&mut inbound) {
            Ok(n) => {
                buffer.push(&inbound[..n]);
                if inbound[..n].contains(&0) {
                    while let Some(frame) = buffer.pop_frame() {
                        match decode::<TelemetryData>(&frame) {
                            Ok(packet) => {
                                let out: OutboundData = OutboundData::Text(
                                    serde_json::to_string(&OutboundMessages::Telemetry(packet))?
                                );
                                main_tx.blocking_send(out);
                            },
                            Err(e) => eprintln!("Error decoding packet: {e:?}")
                        }
                    }
                }
            }
            Err(ref e) if e.kind() == std::io::ErrorKind::TimedOut => {
                // no data yet. keep waiting
            }
            Err(e) => {
                eprintln!("Error reading from serial port: {:?}", e);
                break;
            }
        }
    }

    Ok(())
}