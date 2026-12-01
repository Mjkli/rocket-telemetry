# Flight Computer

Rust firmware for an ESP32-S3 rocket flight computer. The firmware reads an MPU6050 inertial measurement unit and BMP280 pressure sensor, estimates roll and pitch, calculates pressure-derived altitude, and sends structured telemetry over UART.

## Overview

The application initializes a shared 400 kHz I2C bus, calibrates its sensors, and runs a sensor and telemetry loop every 150 ms.

At startup:

1. The red status LED is turned on.
2. The MPU6050 gyro bias and variance are calculated from 2,000 stationary samples.
3. Accelerometer and accelerometer-angle variances are collected from 2,000 samples.
4. BMP280 pressure is sampled 10 times to establish a reference pressure.
5. The red LED is turned off and the green status LED is turned on.

The telemetry loop propagates roll and pitch from gyro readings, compares those estimates with accelerometer-derived angles, and applies a lightweight Kalman-style measurement update. Pressure readings are converted to relative altitude and added to a configurable mean-sea-level reference.

## Hardware

| Function | ESP32-S3 pin |
| --- | --- |
| I2C SDA | GPIO11 |
| I2C SCL | GPIO12 |
| UART TX | GPIO9 |
| UART RX | GPIO6 |
| Red status LED | GPIO0 |
| Green status LED | GPIO46 |

UART is configured for 9600 baud with a 256-byte TX FIFO. I2C is shared by:

- MPU6050 accelerometer and gyroscope
- BMP280 temperature and pressure sensor

The BMP280 is configured for normal mode with 8x oversampling for both temperature and pressure.

## Sensor Processing

### MPU6050

The startup calibration computes the average gyro reading as a bias and calculates sample variance. Each loop subtracts the bias from the raw gyro readings and integrates the corrected X and Y axes using elapsed wall time to estimate roll and pitch.

Roll and pitch are also calculated from the accelerometer gravity vector. Startup samples are used to estimate the accelerometer-angle measurement variance, which controls the Kalman-style gain.

The orientation estimate is not a full attitude system and does not incorporate yaw or flight-model constraints.

### BMP280

The firmware averages 10 pressure readings, in hectopascals, after a 100 ms sensor settling delay. That average becomes the reference pressure for the current session.

Set `REFERENCE_ALTITUDE_MSL` near the top of `src/main.rs` to the launch-site elevation above mean sea level:

```rust
const REFERENCE_ALTITUDE_MSL: f64 = 26.0;
```

The reported altitude is:

```text
REFERENCE_ALTITUDE_MSL + pressure-derived change from reference pressure
```

The pressure-to-altitude conversion rounds the relative result to three decimal places.

## Telemetry

Each loop creates a `TelemetryData` value from `libraries/protocol`:

| Field | Meaning |
| --- | --- |
| `roll` | Estimated roll in degrees |
| `pitch` | Estimated pitch in degrees |
| `altitude` | MSL-adjusted altitude in meters |
| `temperature` | BMP280 temperature |
| `flight_state` | Current `FlightState`; currently always `Preflight` |
| `count` | Monotonically increasing 16-bit packet counter |
| `time` | Firmware uptime in milliseconds |

The telemetry frame is:

```text
COBS(postcard(TelemetryData) + CRC16_BIG_ENDIAN) + 0x00
```

The shared protocol crate serializes the payload with `postcard`, appends a CRC-16/IBM-SDLC checksum, COBS-encodes the payload, and appends `0x00` as the packet delimiter. UART receives each complete frame at 9600 baud.

## Current Status

Implemented:

- ESP-IDF application startup and logging
- Shared I2C bus initialization
- MPU6050 startup calibration and gyro bias correction
- Accelerometer angle measurements and variance estimation
- Roll and pitch Kalman-style fusion
- BMP280 temperature and pressure acquisition
- Startup pressure calibration
- Pressure-derived altitude
- CRC- and COBS-protected UART telemetry
- Startup status LEDs

Not implemented yet:

- Flight-state detection
- Apogee and descent detection
- Autonomous parachute deployment
- Persistent in-flight data logging
- Sensor error recovery and packet retry handling

`FlightState` includes `Preflight`, `Launch`, `Apogee`, `Descent`, and `Landed`, but the current firmware sends `Preflight` in every packet.

## Build

The project uses the ESP Rust toolchain selected by `rust-toolchain.toml` and targets `xtensa-esp32s3-espidf`, as configured in `.cargo/config.toml`.

From this directory:

```sh
cargo build
```

For a release build:

```sh
cargo build --release
```

The build requires the ESP Rust toolchain and ESP-IDF environment dependencies. The project does not use Arduino or PlatformIO.

## Flashing and Monitoring

The Cargo runner is configured to use `espflash`:

```toml
runner = "espflash flash --monitor"
```

From this directory, this command builds and flashes the firmware when a compatible ESP32-S3 board is attached and visible to `espflash`:

```sh
cargo run
```

Use `espflash` directly if you need to select a serial port or configure flashing options explicitly.

## Tests

The firmware module contains unit tests for pressure-to-altitude behavior. Run them as part of the firmware test workflow when the ESP test target is available:

```sh
cargo test
```

## Project Files

- `src/main.rs` - Firmware entry point, sensor calibration, orientation loop, altitude calculation, and UART output
- `build.rs` - ESP-IDF build integration
- `Cargo.toml` - Rust dependencies and ESP-IDF configuration
- `rust-toolchain.toml` - ESP Rust toolchain selection
- `.cargo/config.toml` - ESP32-S3 target and `espflash` runner configuration
- `../libraries/protocol/` - Shared telemetry model and binary frame encoder/decoder
