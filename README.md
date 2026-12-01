# Rocket Telemetry

Rocket Telemetry is an end-to-end telemetry pipeline built around an ESP32-S3 flight computer, a Rust ground station, a shared binary protocol, and a Tauri/React visualization client.

```text
MPU6050 + BMP280
       |
  ESP32-S3 flight computer
       |  DX-LR32 TX over UART
       |
  DX-LR32 RF link
       |
       |  9600 baud UART to ground computer
       v
  Rust ground station
       |  serial parsing
       |  WebSocket JSON
       +--> message port :8080
       +--> stream port  :8081
                    |
              React/Tauri UI
```

## Repository Layout

| Path | Purpose |
| --- | --- |
| `flight-computer/` | ESP-IDF Rust firmware for sensor acquisition, calibration, orientation estimation, altitude calculation, and UART transmission |
| `ground-station/` | Rust serial receiver that decodes telemetry and broadcasts it over WebSockets |
| `libraries/protocol/` | Shared postcard/CRC-16/COBS encoding and the `TelemetryData` data model |
| `libraries/websocket/` | Reusable Tokio WebSocket server and client experiment code |
| `desktop-application/flight-viz/` | Tauri 2 + React 19 + TypeScript + Vite visualization application |
| `desktop-application/websocket/` | Standalone React WebSocket client application used for integration experiments |
| `notes/` | Timestamped implementation notes and design decisions |

## Current Implementation Status

The core sensor-to-ground-station pipeline is implemented:

- The flight computer initializes a shared 400 kHz I2C bus.
- MPU6050 gyro and accelerometer readings are collected and calibrated at startup.
- BMP280 pressure and temperature readings are collected with 8x oversampling.
- Roll and pitch are estimated with gyro propagation and accelerometer measurement updates.
- Pressure-derived altitude is added to a configurable mean-sea-level launch-site elevation.
- `TelemetryData` packets are serialized, CRC-protected, COBS-framed, and sent over UART.
- The ground station reads `/dev/serial0`, extracts zero-delimited frames, validates/decodes them, and sends JSON telemetry messages to WebSocket clients.

The following areas are only partially implemented or are still under development:

- `FlightState` exists, but the flight computer currently always emits `Preflight`.
- No autonomous parachute or recovery logic is implemented.
- Telemetry is not persisted or replayed.
- The main desktop visualization is still only a WebSocket connection indicator.
- The standalone desktop WebSocket app is an integration experiment rather than a completed dashboard.
- The ground station has separate message and stream WebSocket concepts, but the message input path is not yet implemented.

## Flight Computer

The firmware is in `flight-computer/` and uses the ESP-IDF Rust toolchain. The firmware entry point is `src/main.rs`.

### Hardware

| Signal | ESP32-S3 pin |
| --- | --- |
| I2C SDA | GPIO11 |
| I2C SCL | GPIO12 |
| UART TX | GPIO9 |
| UART RX | GPIO6 |
| Red status LED | GPIO0 |
| Green status LED | GPIO46 |

The status LEDs indicate startup/calibration state: the red LED is on during initialization and turned off after calibration, while the green LED is turned on.

UART is configured for 9600 baud, 8 data bits, no parity, one stop bit, and no flow control.

### Sensor loop

- MPU6050 startup calibration collects 2,000 samples for gyro bias and variance and 2,000 samples for accelerometer calibration.
- BMP280 startup pressure calibration averages 10 readings to establish a reference pressure.
- `REFERENCE_ALTITUDE_MSL` in `src/main.rs` is the launch-site elevation in meters.
- The loop runs every 150 ms.
- Startup MPU and BMP data sharing uses `shared-bus`.

The telemetry packet includes:

- `roll`: estimated roll in degrees
- `pitch`: estimated pitch in degrees
- `altitude`: meters, based on pressure plus the configured MSL offset
- `temperature`: BMP280 temperature
- `flight_state`: current flight state enum
- `count`: 16-bit sequence counter
- `time`: firmware uptime in milliseconds

Build the firmware:

```sh
cd flight-computer
cargo build
```

For a release build:

```sh
cd flight-computer
cargo build --release
```

## Ground Station

The ground station is a Tokio/Rust application in `ground-station/`. It opens `/dev/serial0` at 9600 baud and reads it in a blocking task.

`DataRingBuffer` collects incoming bytes and extracts complete frames delimited by `0x00`. Each frame is passed to `protocol::decode::<TelemetryData>()`. Valid packets are converted to JSON with `OutboundMessages::Telemetry(...)` and sent to the stream WebSocket channel.

The WebSocket servers listen on all interfaces:

| Port | Purpose |
| --- | --- |
| `8080` | Message WebSocket |
| `8081` | Telemetry stream WebSocket |

Run it on Linux or a Raspberry Pi:

```sh
cd ground-station
cargo run
```

The process requires access to `/dev/serial0`.

The `ground-station/Cross.toml` configuration is available for cross-compilation workflows.

## Shared Protocol

The `libraries/protocol/` crate contains the wire format and shared data types.

Each encoded frame is produced as:

```text
COBS(postcard(TelemetryData) + CRC16_BE) + 0x00
```

The operations are:

1. Serialize the Rust value with `postcard`.
2. Calculate CRC-16/IBM-SDLC over the serialized payload.
3. Append the two CRC bytes in big-endian order.
4. COBS-encode the payload and CRC.
5. Append `0x00` as the packet delimiter.

The shared payload is:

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

The Rust API is:

```rust
pub fn encode<T>(value: &T) -> anyhow::Result<Vec<u8>>
where
    T: serde::Serialize;

pub fn decode<T>(data: &[u8]) -> anyhow::Result<T>
where
    T: serde::de::DeserializeOwned;
```

Run protocol tests from the repository:

```sh
cd libraries/protocol
cargo test
```

## WebSocket Transport

Ground-station outbound telemetry is wrapped in a tagged JSON envelope:

```json
{
  "_type": "Telemetry",
  "fields": {}
}
```

`libraries/websocket/server/` contains the reusable server implementation. It manages client connections, reply/broadcast commands, and per-client WebSocket tasks with Tokio.

The `desktop-application/flight-viz/src/App.tsx` currently connects to two fixed addresses:

- `ws://192.168.0.118:8080`
- `ws://192.168.0.118:8081`

The stream connection status can be tracked directly from the WebSocket instance:

```tsx
const [isConnected, setIsConnected] = React.useState(
  connections.stream.readyState === WebSocket.OPEN,
);

React.useEffect(() => {
  const stream = connections.stream;

  const handleOpen = () => setIsConnected(true);
  const handleClose = () => setIsConnected(false);

  stream.addEventListener("open", handleOpen);
  stream.addEventListener("close", handleClose);

  return () => {
    stream.removeEventListener("open", handleOpen);
    stream.removeEventListener("close", handleClose);
  };
}, []);
```

That IP is a local deployment address and must be changed to the ground-station host when used elsewhere.

## Desktop Application

Requirements:

- Node.js and npm
- Rust
- Tauri 2 host prerequisites

Install and run the frontend:

```sh
cd desktop-application/flight-viz
npm install
npm run dev
```

Build the frontend:

```sh
npm run build
```

Run the Tauri application:

```sh
npm run tauri dev
```

The standalone `desktop-application/websocket/` project can be started independently with `npm install` and `npm run dev`.

## Development Notes

- Component documentation is available in `flight-computer/ReadMe.md`, `ground-station/Readme.md`, `libraries/protocol/Readme.md`, and `desktop-application/Readme.md`.
- Timestamped design and implementation logs are in `notes/`.
- Keep the shared `TelemetryData` model and WebSocket message envelope in sync across Rust and TypeScript.
