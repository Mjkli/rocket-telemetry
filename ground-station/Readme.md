# Ground Station

The ground-station application receives rocket telemetry through a DX-LR32 RF module over RF, with UART used as the communication medium between the DX-LR32 module and the ground computer. It validates and decodes each packet and publishes the telemetry to WebSocket clients.

It is written in Rust with Tokio and is intended to run on Linux, including a Raspberry Pi or another single-board computer.

## Architecture

```text
Flight computer
      |
      | UART to DX-LR32 transmitter
      v
DX-LR32 RF link
      |
      | UART from DX-LR32 receiver
      v
/dev/serial0, 9600 baud
      |
      | blocking serial reader
      v
DataRingBuffer
      |
      | COBS frame + CRC-16 validation
      v
TelemetryData
      |
      | JSON envelope
      v
WebSocket stream :8081
```

The application has three main parts:

- `src/buffer_reader/buf_reader.rs` opens and reads the serial port.
- `src/buffer/buffer.rs` stores incoming bytes and extracts zero-delimited frames.
- `src/interface/outbound.rs` defines the JSON message envelope sent to WebSocket clients.

The shared `protocol` crate in `../libraries/protocol` performs postcard serialization, CRC-16 validation, COBS framing, and deserialization.

## Behavior

At startup, the ground station:

1. Opens `/dev/serial0` at 9600 baud.
2. Configures 8 data bits, no parity, one stop bit, and no flow control.
3. Starts a blocking Tokio task to read the serial stream.
4. Starts WebSocket servers on ports `8080` and `8081`.
5. Waits for telemetry frames and broadcasts valid packets on the stream port.

Serial reads have a 100 ms timeout. Read timeouts are ignored, while other serial errors are printed and stop the reader.

## Packet Processing

Incoming bytes are stored in `DataRingBuffer`, a 256-byte ring buffer. The reader searches for complete frames whose frame length matches `TELEMETRY_DATA_SIZE` and are terminated by `0x00`.

After a frame is found, the protocol decoder:

1. COBS-decodes the frame.
2. Validates the trailing CRC-16/IBM-SDLC value.
3. Removes the CRC.
4. Deserializes the postcard payload as `TelemetryData`.

Invalid or incomplete frames are not broadcast.

The shared telemetry model is:

```rust
pub struct TelemetryData {
    pub roll: f64,
    pub pitch: f64,
    pub altitude: f64,
    pub temperature: f64,
    pub flight_state: FlightState,
    pub count: u16,
    pub time: u128,
}

pub enum FlightState {
    Preflight,
    Launch,
    Apogee,
    Descent,
    Landed,
}
```

## WebSocket Endpoints

The servers listen on all interfaces:

| Port | Purpose | Current behavior |
| --- | --- | --- |
| `8080` | Message WebSocket | Server is started, but no inbound message handling is implemented yet |
| `8081` | Telemetry stream | Broadcasts successfully decoded telemetry frames |

Telemetry is sent as a serde-tagged JSON object:

```json
{
  "_type": "Telemetry",
  "fields": {
    "roll": 12.5,
    "pitch": 4.1,
    "altitude": 123.4,
    "temperature": 21.7,
    "flight_state": "Preflight",
    "count": 42,
    "time": 123456
  }
}
```

Example client address:

```text
ws://<ground-station-host>:8081
```

## Requirements

- Rust with Cargo
- Linux serial access
- A serial device named `/dev/serial0`, or a code/configuration change to use another device
- A local network interface if WebSocket clients connect over the network

The user running the application must have permission to open `/dev/serial0`.

## Build and Run

Build and run from this directory:

```sh
cargo build
cargo run
```

When running successfully, the console reports:

```text
Servers have started: 8080 : 8081
```

To make a release build:

```sh
cargo build --release
```

Run the tests:

```sh
cargo test
```

## Serial Diagnostics

`read_serial.py` is a standalone serial diagnostics helper for the UART link between the ground computer and RF module. It does not decode protocol packets; it prints raw received bytes as hexadecimal and Python byte values.

Read from the default serial device:

```sh
python3 read_serial.py
```

Use another port or baud rate:

```sh
python3 read_serial.py --port /dev/ttyUSB0 --baud 9600
```

Send a repeating test pattern while also reading:

```sh
python3 read_serial.py --send-test --interval 0.1
```

The helper requires Python and the `pyserial` package.

## Cross-Compilation

The ground station includes configuration for an ARM64 target:

- `.cargo/config.toml` sets `aarch64-linux-gnu-gcc` as the linker.
- `Cross.toml` defines a Docker-based cross build using `ghcr.io/cross-rs/aarch64-unknown-linux-gnu:edge`.

With `cross` and Docker installed, the ARM64 release build can be started with:

```sh
cross build --target aarch64-unknown-linux-gnu --release
```

## Project Layout

- `src/main.rs` - async entry point
- `src/lib.rs` - starts the serial reader and WebSocket servers
- `src/buffer/buffer.rs` - fixed-size ring buffer and frame extraction
- `src/buffer_reader/buf_reader.rs` - serial configuration and packet decoding
- `src/interface/outbound.rs` - WebSocket telemetry JSON envelope
- `read_serial.py` - raw serial diagnostic utility
- `Cargo.toml` - Rust package and dependencies
- `Cross.toml` - ARM64 cross-compilation container configuration
- `.cargo/config.toml` - ARM64 linker configuration

Related code:

- `../libraries/protocol` - shared packet encoding and decoding
- `../libraries/websocket/server` - reusable Tokio WebSocket server
- `../flight-computer` - telemetry transmitter that sends packets over UART to a DX-LR32 RF module

## Current Limitations

- The serial port is hard-coded as `/dev/serial0`.
- The baud rate is fixed at 9600.
- Telemetry is broadcast but not persisted or archived.
- The port `8080` message server does not process inbound application messages yet.
- The ring buffer requires a fixed expected telemetry size and zero-delimited frames.
- The WebSocket stream and message server addresses are fixed to `0.0.0.0:8080` and `0.0.0.0:8081`.
