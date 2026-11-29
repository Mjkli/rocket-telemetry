use protocol::telemetry_data::{TelemetryData};


enum OutboundMessages {
    Telemetry(TelemetryData)
}