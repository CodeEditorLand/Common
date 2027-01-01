//! # Transport::Manifest::Validate::CheckIdentifier: refuse an empty identifier or one carrying whitespace/control characters

/// Refuse an empty identifier or one carrying whitespace/control characters.
pub(in crate::Communication::Transport::Contract::Manifest) fn Fn(
	Label: &str,

	Value: &str,
) -> Result<(), String> {
	if Value.is_empty() {
		return Err(format!("{Label} cannot be empty"));
	}

	if Value.trim() != Value {
		return Err(format!(
			"{Label} cannot have leading or trailing whitespace: {Value}"
		));
	}

	if Value.chars().any(|Each| Each.is_whitespace() || Each.is_control()) {
		return Err(format!(
			"{Label} cannot contain whitespace or control characters: {Value}"
		));
	}

	Ok(())
}
