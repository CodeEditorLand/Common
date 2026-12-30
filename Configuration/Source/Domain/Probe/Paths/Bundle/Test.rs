//! # Common::Probe::Paths::Bundle::Test: portable bundled extension roots

/// The portable package's built-in roots must be trusted by `PathSecurity`
/// so the live extension scan can read `app/Static/extensions`.
#[test]
fn bundle_table_includes_portable_static_roots() {

	for Expected in [
		super::super::super::Extensions::ExtensionScan::Path::ExecutableStaticExtensionsPath::Const,

		super::super::super::Extensions::ExtensionScan::Path::ExecutableStaticApplicationPath::Const,

		super::super::super::Extensions::ExtensionScan::Path::StaticExtensionsPath::Const,

		super::super::super::Extensions::ExtensionScan::Path::StaticApplicationPath::Const,
	] {
		assert!(
			super::Table.contains(&Expected),

			"missing bundled extension root {Expected}"
		);
	}
}
