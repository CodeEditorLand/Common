//! # Project::Support::Text::Origin_Line: Renders the canonical `RouteOrigin` provenance constant.

/// Renders the canonical `RouteOrigin` provenance constant.
pub(in crate::Domain::Route::Project) fn Fn(Source: &str) -> String {
	format!(
		"const RouteOrigin = {{ Certificate: \"\", Generator: \"Maintain Codegen Route\", Source: \"{}\", UpstreamDigest: \"\", UpstreamVersion: \"\" }} as const;\n\n",
		Quote::Fn(Source)
	)
}

use super::{Quote};
