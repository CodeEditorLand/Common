//! # Surface::Identity::Validate::Check_VSCode: validate the module-path, symbol and member segments of a VSCode id

/// Validates the module-path, symbol and member segments of a `VSCode/` id.
pub(in crate::Runtime::Surface::Identity) fn Fn(
	Surface: &str,

	Rest: &str,
) -> Result<super::super::Kind::IdentityKindEnum, String> {
	let Parts: Vec<&str> = Rest.split('/').collect();

	if Parts.len() < 3 {
		return Err(format!(
			"surface id `{Surface}` is not VSCode/<module-path>/<Symbol>/<member>"
		));
	}

	let Symbol = Parts[Parts.len() - 2];

	let Member = Parts[Parts.len() - 1];

	if !super::Identifier::Fn(Symbol) || !super::Identifier::Fn(Member) {
		return Err(format!(
			"surface id `{Surface}` is not VSCode/<module-path>/<Symbol>/<member>"
		));
	}

	if Parts[..Parts.len() - 2]
		.iter()
		.any(|Part| !super::Safe_Path_Segment::Fn(*Part))
	{
		return Err(format!(
			"surface id `{Surface}` is not VSCode/<module-path>/<Symbol>/<member>"
		));
	}

	Ok(super::super::Kind::IdentityKindEnum::VSCode)
}
