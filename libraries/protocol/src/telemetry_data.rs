use serde::{Serialize, Deserialize};

pub const TELEMETRY_DATA_SIZE: i32 = 42;

#[derive(Serialize, Deserialize, Debug)]
pub struct TelemetryData {
    pub roll: f64,
    pub pitch: f64,
    pub altitude: f64,
    pub temperature: f64,
    pub flight_state: FlightState,
    #[serde(with = "postcard::fixint::le")]
    pub count: u16,
    pub time: u128,
}

#[derive(Serialize, Deserialize, Debug)]
pub enum FlightState {
    Preflight,
    Launch,
    Apogee,
    Descent,
    Landed,
}