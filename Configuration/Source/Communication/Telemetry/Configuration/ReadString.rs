//! # Telemetry::Configuration::ReadString: reads one string variable, treating an unset or empty value as Fallback

/// Reads one string variable, treating an unset or empty value as `Fallback`.
pub(super) fn Fn(Key:&str, Fallback:&str) -> String {

	std::env::var(Key)
		.ok()
		.filter(|V| !V.is_empty())
		.unwrap_or_else(|| Fallback.to_string())
}
