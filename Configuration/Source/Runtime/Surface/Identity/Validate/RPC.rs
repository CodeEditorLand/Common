//! # Surface::Identity::Validate::RPC: build an RPC family id

/// Builds an RPC family id with an optional `$<method>` segment.
pub(in crate::Runtime::Surface::Identity) fn Fn(
	Family: &str,

	Shape: &str,

	Method: Option<&str>,
) -> String {
	match Method {
		Some(Method) => format!("{Family}/{Shape}/${Method}"),

		None => format!("{Family}/{Shape}"),
	}
}
