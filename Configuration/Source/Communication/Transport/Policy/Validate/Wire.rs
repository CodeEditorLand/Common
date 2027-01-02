//! # Transport::Policy::Validate::Wire: validate the projected channel wire list
//!
//! ## Contract
//!
//! - `Fn(&[String]) -> Result<(), String>`: refuses an empty or repeated projected
//!   channel wire; returns the first refusal.
//!
//! ## Limits
//!
//! - Pure validation; no I/O and no mutation of the wire list.

/// Validate the projected channel wire list.
///
/// # Errors
///
/// Returns a refusal naming the first empty or repeated wire.
pub fn Fn(Wires: &[String]) -> Result<(), String> {
	let mut Seen: Vec<&str> = Vec::new();

	for Wire in Wires {
		if Wire.is_empty() {
			return Err(String::from(
				"transport policy: channel wire must be non-empty",
			));
		}

		if Seen.contains(&Wire.as_str()) {
			return Err(format!(
				"transport policy: channel wire {Wire} is repeated"
			));
		}

		Seen.push(Wire.as_str());
	}

	Ok(())
}
