//! # Probe::ExtensionScan::Path::BuiltinScanPaths::Test: bundled root ordering

/// The portable package ships `app/Static/extensions`; it must be probed
/// before the canonical `Static/Application/extensions` copy so a root with
/// the real built-in tree wins.
#[test]
fn bundled_static_roots_are_ordered() {

	let Paths = super::Const;

	let ExtensionsAt = Paths
		.iter()
		.position(|Each| {
			*Each == super::super::ExecutableStaticExtensionsPath::Const
		})
		.expect("Static/extensions missing from BuiltinScanPaths");

	let ApplicationAt = Paths
		.iter()
		.position(|Each| {
			*Each == super::super::ExecutableStaticApplicationPath::Const
		})
		.expect("Static/Application/extensions missing from BuiltinScanPaths");

	assert!(ExtensionsAt < ApplicationAt);
}
