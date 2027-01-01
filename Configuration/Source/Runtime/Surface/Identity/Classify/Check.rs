//! # Surface::Identity::Classify::Check: validate a surface id and return its family

/// Validates `Surface` against the grammar and returns its family.
pub fn Fn(Surface:&str) -> Result<super::super::Kind::IdentityKindEnum, String> {

	if Surface.is_empty() {
		return Err("surface id is empty".to_string());
	}

	if let Some(Rest) = Surface.strip_prefix("VSCodeAPI/") {
		let Parts:Vec<&str> = Rest.split('/').collect();

		if Parts.len() != 2
			|| !super::super::Validate::Identifier::Fn(Parts[0])

			|| !super::super::Validate::Identifier::Fn(Parts[1])

		{
			return Err(format!(
				"surface id `{Surface}` is not VSCodeAPI/<namespace>/<member>"
			));
		}

		return Ok(super::super::Kind::IdentityKindEnum::VSCodeAPI);
	}

	if let Some(Rest) = Surface.strip_prefix("ExtHostRPC/") {
		return super::super::Validate::Check_RPC::Fn(
			Surface,

			Rest,

			super::super::Kind::IdentityKindEnum::ExtHostRPC,
		);
	}

	if let Some(Rest) = Surface.strip_prefix("MainThreadRPC/") {
		return super::super::Validate::Check_RPC::Fn(
			Surface,

			Rest,

			super::super::Kind::IdentityKindEnum::MainThreadRPC,
		);
	}

	if let Some(Rest) = Surface.strip_prefix("Node/") {
		if Rest.contains('/') || !super::super::Validate::Identifier::Fn(Rest) {
			return Err(format!(
				"surface id `{Surface}` is not Node/<builtin>"
			));
		}

		return Ok(super::super::Kind::IdentityKindEnum::Node);
	}

	if let Some(Rest) = Surface.strip_prefix("VSCode/") {
		return super::super::Validate::Check_VSCode::Fn(Surface, Rest);
	}

	if Surface.chars().any(|Each| Each.is_whitespace() || Each.is_control()) {
		return Err(format!(
			"surface id `{Surface}` contains whitespace or control characters"
		));
	}

	Ok(super::super::Kind::IdentityKindEnum::Other)
}
