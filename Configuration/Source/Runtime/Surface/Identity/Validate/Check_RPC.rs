//! # Surface::Identity::Validate::Check_RPC: validate the shape and optional method segments of an RPC surface

/// Validates the shape and optional method segments of an RPC surface.
pub(in crate::Runtime::Surface::Identity) fn Fn(
	Surface: &str,

	Rest: &str,

	Family: super::super::Kind::IdentityKindEnum,
) -> Result<super::super::Kind::IdentityKindEnum, String> {
	let Parts: Vec<&str> = Rest.split('/').collect();

	match Parts.as_slice() {
		[Shape] if super::Identifier::Fn(*Shape) => Ok(Family),

		[Shape, Method]
			if super::Identifier::Fn(*Shape)
				&& (*Method)
					.strip_prefix('$')
					.is_some_and(super::Identifier::Fn) =>
		{
			Ok(Family)
		},

		_ => {
			Err(format!(
				"surface id `{Surface}` is not <family>/<Shape>[/$<method>]"
			))
		},
	}
}
