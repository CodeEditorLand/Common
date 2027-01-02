//! # Telemetry::Schema::Name::Error: OTel span name for an error event of one tier

/// OTel span name for an error event of one tier.
pub fn Fn(Tier: &str) -> String { format!("land:{}:error", Tier) }
