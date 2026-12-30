//! # Common::EnvironmentDescriptor::Test: checked-in environment descriptor projection drift test
//!
//! ## Contract
//!
//! - `RendersCheckedInTypeScriptProjection`: `Project::Fn()` is byte-identical
//!   to the one checked-in Common projection
//!   `Element/Common/TypeScript/Generated/EnvironmentDescriptor.ts`.
//! - `MUST` fail on any drift; no silent skip.

/// The rendered TypeScript projection matches the one checked-in Common
/// projection.
#[test]
fn RendersCheckedInTypeScriptProjection() {

	assert_eq!(
		super::Project::Fn(),

		include_str!(
			"../../../../TypeScript/Generated/EnvironmentDescriptor.ts"
		)
	);
}
