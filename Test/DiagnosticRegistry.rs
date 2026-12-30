//! # Common::Test::DiagnosticRegistry: checked-in diagnostic registry drift tests
//!
//! ## Contract
//!
//! - `TypeScript_Registry_Matches_Hosted_Renderer`: the checked-in
//!   `TypeScript/Function/DiagnosticRegistry.ts` and
//!   `TypeScript/Function/DiagnosticRegistry/Constants.ts` equal the bytes
//!   rendered by `Hosted::Diagnostic::CodeRegistry::Render_TypeScript()` and
//!   `Render_TypeScript_Constants()`.
//! - `MUST` fail on any drift; no silent skip.
//!
//! Because: Common owns the generated TypeScript artifacts, so the checked-in
//! parity check lives with the artifact owner instead of Hosted reading another
//! Element's source tree.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

#[test]
fn TypeScript_Registry_Matches_Hosted_Renderer() {

	let Rendered =
		Hosted::Diagnostic::CodeRegistry::Render_TypeScript().replace("\r\n", "\n");

	let Checked_In =
		include_str!("../TypeScript/Function/DiagnosticRegistry.ts")
			.replace("\r\n", "\n");

	assert_eq!(Rendered, Checked_In);

	let Rendered_Constants =
		Hosted::Diagnostic::CodeRegistry::Render_TypeScript_Constants()
			.replace("\r\n", "\n");

	let Checked_In_Constants = include_str!(
		"../TypeScript/Function/DiagnosticRegistry/Constants.ts"
	)
	.replace("\r\n", "\n");

	assert_eq!(Rendered_Constants, Checked_In_Constants);
}
