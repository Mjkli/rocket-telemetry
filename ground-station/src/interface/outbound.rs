use protocol::telemetry_data::{TelemetryData};
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize)]
#[serde(tag = "_type", content = "fields")]
pub enum OutboundMessages {
    Telemetry(TelemetryData)
}