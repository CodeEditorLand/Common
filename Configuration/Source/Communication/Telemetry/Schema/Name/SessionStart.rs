//! # Telemetry::Schema::Name::SessionStart: OTel span name for a session-start event of one tier

/// OTel span name for a session-start event of one tier.
pub fn Fn(Tier: &str) -> String {
	format!("land:{}:session:start", Tier)
}
